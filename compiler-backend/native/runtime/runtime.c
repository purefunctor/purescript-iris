#include "iris.h"

#include <math.h>
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unwind.h>

enum { IRIS_SMALL_WORDS = 32, IRIS_CHUNK_BYTES = 1 << 20 };

typedef struct iris_free_cell {
  struct iris_free_cell *next;
} iris_free_cell;

static iris_free_cell *iris_free_lists[IRIS_SMALL_WORDS + 1];
static char *iris_chunk_cursor;
static char *iris_chunk_end;

static uint64_t iris_statistics_allocations;
static uint64_t iris_statistics_reuses;
static uint64_t iris_statistics_live_bytes;
static uint64_t iris_statistics_peak_bytes;
static uint64_t iris_statistics_live_objects;
static uint64_t iris_statistics_immortal_bytes;

typedef struct iris_string_buffer {
  iris_object header;
  uint64_t capacity;
  uint64_t start;
  uint64_t end;
  uint16_t units[];
} iris_string_buffer;

static uint32_t iris_string_kind(const iris_object *object) { return IRIS_TAG(object) & IRIS_STRING_KIND_MASK; }

static uint64_t iris_words(uint64_t size) { return (size + 7) / 8; }

static void iris_account(int64_t bytes) {
  iris_statistics_live_bytes += (uint64_t)bytes;
  if (iris_statistics_live_bytes > iris_statistics_peak_bytes) {
    iris_statistics_peak_bytes = iris_statistics_live_bytes;
  }
}

void *iris_alloc(uint64_t size) {
  uint64_t words = iris_words(size);
  iris_statistics_allocations++;
  iris_statistics_live_objects++;
  iris_account((int64_t)(words * 8));
  if (words > IRIS_SMALL_WORDS) {
    void *memory = malloc(words * 8);
    if (memory == NULL) iris_fail("out of memory");
    return memory;
  }
  iris_free_cell *cell = iris_free_lists[words];
  if (cell != NULL) {
    iris_free_lists[words] = cell->next;
    return cell;
  }
  uint64_t bytes = words * 8;
  if (iris_chunk_cursor == NULL || (uint64_t)(iris_chunk_end - iris_chunk_cursor) < bytes) {
    iris_chunk_cursor = malloc(IRIS_CHUNK_BYTES);
    if (iris_chunk_cursor == NULL) iris_fail("out of memory");
    iris_chunk_end = iris_chunk_cursor + IRIS_CHUNK_BYTES;
  }
  void *memory = iris_chunk_cursor;
  iris_chunk_cursor += bytes;
  return memory;
}

static uint64_t iris_object_size(iris_object *object) {
  switch (IRIS_KIND(object)) {
  case IRIS_KIND_DATA:
    return 8 + 8 * (uint64_t)IRIS_COUNT_FIELD(object);
  case IRIS_KIND_CLOSURE:
  case IRIS_KIND_RECORD:
    return 16 + 8 * (uint64_t)IRIS_COUNT_FIELD(object);
  case IRIS_KIND_ARRAY:
    return 16 + 8 * iris_array_capacity((iris_array *)object);
  case IRIS_KIND_STRING:
    switch (iris_string_kind(object)) {
    case IRIS_STRING_VIEW:
      return sizeof(iris_string_view);
    case IRIS_STRING_BUFFER:
      return sizeof(iris_string_buffer) + 2 * ((iris_string_buffer *)object)->capacity;
    default:
      return 16 + 2 * ((iris_string *)object)->length;
    }
  case IRIS_KIND_REFERENCE:
    return 16;
  case IRIS_KIND_FOREIGN:
    return ((iris_foreign *)object)->size;
  default:
    iris_fail("invariant violated: freeing an object of unknown kind");
  }
}

void iris_free(iris_object *object) {
  uint64_t words = iris_words(iris_object_size(object));
  iris_statistics_live_objects--;
  iris_account(-(int64_t)(words * 8));
  if (words > IRIS_SMALL_WORDS) {
    free(object);
    return;
  }
  iris_free_cell *cell = (iris_free_cell *)object;
  cell->next = iris_free_lists[words];
  iris_free_lists[words] = cell;
}

void iris_count_reuse(void) { iris_statistics_reuses++; }

static iris_object **iris_release_stack;
static size_t iris_release_capacity;

static void iris_release_push(size_t *length, iris_object *object) {
  if (*length == iris_release_capacity) {
    iris_release_capacity = iris_release_capacity == 0 ? 256 : iris_release_capacity * 2;
    iris_release_stack = realloc(iris_release_stack, iris_release_capacity * sizeof *iris_release_stack);
    if (iris_release_stack == NULL) iris_fail("out of memory");
  }
  iris_release_stack[(*length)++] = object;
}

static void iris_release_child(size_t *length, iris_value value) {
  if (!iris_is_object(value)) return;
  iris_object *child = iris_as_object(value);
  if (child->count == 1) {
    iris_release_push(length, child);
  } else if (child->count != 0) {
    child->count--;
  }
}

static void iris_release_drain(size_t length) {
  while (length > 0) {
    iris_object *current = iris_release_stack[--length];
    switch (IRIS_KIND(current)) {
    case IRIS_KIND_DATA:
      for (uint32_t index = 0; index < IRIS_COUNT_FIELD(current); index++) {
        iris_release_child(&length, iris_fields(current)[index]);
      }
      break;
    case IRIS_KIND_CLOSURE: {
      iris_closure *closure = (iris_closure *)current;
      for (uint32_t index = 0; index < IRIS_COUNT_FIELD(current); index++) {
        iris_release_child(&length, closure->captures[index]);
      }
      break;
    }
    case IRIS_KIND_RECORD: {
      iris_record *record = (iris_record *)current;
      for (uint32_t index = 0; index < IRIS_COUNT_FIELD(current); index++) {
        iris_release_child(&length, record->values[index]);
      }
      break;
    }
    case IRIS_KIND_ARRAY: {
      iris_array *array = (iris_array *)current;
      for (uint64_t index = 0; index < array->length; index++) {
        iris_release_child(&length, array->elements[index]);
      }
      break;
    }
    case IRIS_KIND_REFERENCE:
      iris_release_child(&length, ((iris_reference *)current)->value);
      break;
    case IRIS_KIND_STRING:
      if (iris_string_kind(current) == IRIS_STRING_VIEW) {
        iris_release_child(&length, iris_from_object(((iris_string_view *)current)->owner));
      }
      break;
    case IRIS_KIND_FOREIGN: {
      iris_foreign *foreign = (iris_foreign *)current;
      foreign->release(foreign, (iris_release_context *)&length);
      break;
    }
    default:
      break;
    }
    iris_free(current);
  }
}

void iris_release(iris_object *object) {
  size_t length = 0;
  iris_release_push(&length, object);
  iris_release_drain(length);
}

void iris_release_value(iris_release_context *context, iris_value value) {
  iris_release_child((size_t *)context, value);
}

iris_foreign *iris_foreign_new(uint64_t size, void (*release)(iris_foreign *foreign, iris_release_context *context)) {
  iris_foreign *foreign = iris_alloc(size);
  foreign->header.count = 1;
  foreign->header.meta = IRIS_META(IRIS_KIND_FOREIGN, 0, 0);
  foreign->release = release;
  foreign->size = size;
  return foreign;
}

static iris_reference **iris_immortal_references;
static size_t iris_immortal_reference_count;
static size_t iris_immortal_reference_capacity;

static void iris_record_immortal_reference(iris_reference *reference) {
  if (iris_immortal_reference_count == iris_immortal_reference_capacity) {
    iris_immortal_reference_capacity = iris_immortal_reference_capacity == 0 ? 8 : iris_immortal_reference_capacity * 2;
    iris_immortal_references =
        realloc(iris_immortal_references, sizeof(iris_reference *) * iris_immortal_reference_capacity);
    if (iris_immortal_references == NULL) iris_fail("out of memory");
  }
  iris_immortal_references[iris_immortal_reference_count++] = reference;
}

static iris_foreign **iris_immortal_foreigns;
static size_t iris_immortal_foreign_count;
static size_t iris_immortal_foreign_capacity;

static void iris_record_immortal_foreign(iris_foreign *foreign) {
  if (iris_immortal_foreign_count == iris_immortal_foreign_capacity) {
    iris_immortal_foreign_capacity = iris_immortal_foreign_capacity == 0 ? 8 : iris_immortal_foreign_capacity * 2;
    iris_immortal_foreigns = realloc(iris_immortal_foreigns, sizeof(iris_foreign *) * iris_immortal_foreign_capacity);
    if (iris_immortal_foreigns == NULL) iris_fail("out of memory");
  }
  iris_immortal_foreigns[iris_immortal_foreign_count++] = foreign;
}

static void iris_release_immortal_references(void) {
  for (size_t index = 0; index < iris_immortal_reference_count; index++) {
    iris_reference *reference = iris_immortal_references[index];
    iris_value value = reference->value;
    reference->value = IRIS_UNIT;
    iris_drop(value);
  }
  free(iris_immortal_references);
  iris_immortal_references = NULL;
  iris_immortal_reference_count = 0;

  for (size_t index = 0; index < iris_immortal_foreign_count; index++) {
    size_t length = 0;
    iris_foreign *foreign = iris_immortal_foreigns[index];
    foreign->release(foreign, (iris_release_context *)&length);
    iris_release_drain(length);
  }
  free(iris_immortal_foreigns);
  iris_immortal_foreigns = NULL;
  iris_immortal_foreign_count = 0;
}

static void iris_immortal_child(size_t *length, iris_value value) {
  if (!iris_is_object(value)) return;
  iris_object *child = iris_as_object(value);
  if (child->count != 0) iris_release_push(length, child);
}

void iris_make_immortal(iris_value value) {
  size_t length = 0;
  iris_immortal_child(&length, value);
  while (length > 0) {
    iris_object *current = iris_release_stack[--length];
    if (current->count == 0) continue;
    current->count = 0;
    uint64_t bytes = iris_words(iris_object_size(current)) * 8;
    iris_statistics_live_objects--;
    iris_account(-(int64_t)bytes);
    iris_statistics_immortal_bytes += bytes;
    switch (IRIS_KIND(current)) {
    case IRIS_KIND_DATA:
      for (uint32_t index = 0; index < IRIS_COUNT_FIELD(current); index++) {
        iris_immortal_child(&length, iris_fields(current)[index]);
      }
      break;
    case IRIS_KIND_CLOSURE: {
      iris_closure *closure = (iris_closure *)current;
      for (uint32_t index = 0; index < IRIS_COUNT_FIELD(current); index++) {
        iris_immortal_child(&length, closure->captures[index]);
      }
      break;
    }
    case IRIS_KIND_RECORD: {
      iris_record *record = (iris_record *)current;
      for (uint32_t index = 0; index < IRIS_COUNT_FIELD(current); index++) {
        iris_immortal_child(&length, record->values[index]);
      }
      break;
    }
    case IRIS_KIND_ARRAY: {
      iris_array *array = (iris_array *)current;
      for (uint64_t index = 0; index < array->length; index++) {
        iris_immortal_child(&length, array->elements[index]);
      }
      break;
    }
    case IRIS_KIND_REFERENCE:
      iris_record_immortal_reference((iris_reference *)current);
      break;
    case IRIS_KIND_STRING:
      if (iris_string_kind(current) == IRIS_STRING_VIEW) {
        iris_immortal_child(&length, iris_from_object(((iris_string_view *)current)->owner));
      }
      break;
    case IRIS_KIND_FOREIGN:
      iris_record_immortal_foreign((iris_foreign *)current);
      break;
    default:
      break;
    }
  }
}

_Noreturn void iris_fail(const char *message) {
  fflush(stdout);
  fprintf(stderr, "iris: %s\n", message);
  exit(70);
}

iris_value iris_error_new(iris_string *message, iris_string *name) {
  iris_object *error = iris_alloc(sizeof(iris_object) + 2 * sizeof(iris_value));
  error->count = 1;
  error->meta = IRIS_META(IRIS_KIND_DATA, 2, 0);
  iris_dup_object(&message->header);
  iris_dup_object(&name->header);
  iris_fields(error)[0] = iris_from_object(&message->header);
  iris_fields(error)[1] = iris_from_object(&name->header);
  return iris_from_object(error);
}

typedef struct iris_handler {
  jmp_buf buffer;
  struct iris_handler *previous;
  uintptr_t frame;
  iris_value error;
} iris_handler;

static iris_handler *iris_current_handler;

__attribute__((noinline)) bool iris_try(iris_value (*body)(void *context), void *context, iris_value *result) {
  iris_handler handler;
  handler.previous = iris_current_handler;
  handler.frame = (uintptr_t)__builtin_frame_address(0);
  handler.error = IRIS_UNIT;
  iris_current_handler = &handler;
  if (setjmp(handler.buffer) == 0) {
    *result = body(context);
    iris_current_handler = handler.previous;
    return true;
  }

  iris_current_handler = handler.previous;
  *result = handler.error;
  return false;
}

_Noreturn static void iris_report_uncaught(iris_value error) {
  fflush(stdout);
  size_t length;
  iris_object *object = iris_as_object(error);
  char *name = iris_string_to_utf8((iris_string *)iris_as_object(iris_fields(object)[1]), &length);
  char *message = iris_string_to_utf8((iris_string *)iris_as_object(iris_fields(object)[0]), &length);
  fprintf(stderr, "%s: %s\n", name, message);
  exit(1);
}

static _Unwind_Reason_Code iris_unwind_stop(int version, _Unwind_Action actions, _Unwind_Exception_Class class,
                                            struct _Unwind_Exception *exception, struct _Unwind_Context *context,
                                            void *argument) {
  (void)version;
  (void)class;
  (void)exception;
  iris_handler *handler = argument;
  if ((actions & _UA_END_OF_STACK) != 0 || _Unwind_GetCFA(context) > handler->frame) {
    longjmp(handler->buffer, 1);
  }
  return _URC_NO_REASON;
}

_Noreturn void iris_throw(iris_value error) {
  static struct _Unwind_Exception exception;
  iris_handler *handler = iris_current_handler;
  if (handler == NULL) {
    iris_report_uncaught(error);
  }

  handler->error = error;
  memset(&exception, 0, sizeof exception);
  _Unwind_ForcedUnwind(&exception, iris_unwind_stop, handler);
  longjmp(handler->buffer, 1);
}

typedef struct iris_cell {
  iris_foreign foreign;
  enum { IRIS_CELL_SUSPENDED, IRIS_CELL_INITIALIZING, IRIS_CELL_READY } state;
  iris_string *name;
  iris_value value;
  size_t index;
} iris_cell;

enum { IRIS_CELL_LIMIT = 256, IRIS_CELL_LIMIT_BYTES = 1 << 20 };

static iris_cell **iris_cells;
static size_t iris_cell_count;
static size_t iris_cell_capacity;
static size_t iris_cell_threshold = IRIS_CELL_LIMIT;
static uint64_t iris_cell_byte_threshold = IRIS_CELL_LIMIT_BYTES;

enum { IRIS_VISITED = 8 };
_Static_assert(IRIS_KIND_FOREIGN < IRIS_VISITED, "the visited mark overlaps an object kind");

typedef struct iris_worklist {
  iris_object **objects;
  size_t count;
  size_t capacity;
  uint64_t words;
} iris_worklist;

static void iris_worklist_push(iris_worklist *worklist, iris_object *object) {
  if (worklist->count == worklist->capacity) {
    worklist->capacity = worklist->capacity == 0 ? 1024 : worklist->capacity * 2;
    worklist->objects = realloc(worklist->objects, worklist->capacity * sizeof *worklist->objects);
    if (worklist->objects == NULL) iris_fail("out of memory");
  }
  worklist->objects[worklist->count++] = object;
}

static void iris_visit_edge(iris_worklist *worklist, iris_value value, bool subtract) {
  if (!iris_is_object(value)) return;
  iris_object *child = iris_as_object(value);
  bool visited = (child->meta & IRIS_VISITED) != 0;
  if (!visited && child->count == 0) return;
  if (subtract) {
    if (!visited) {
      child->meta |= IRIS_VISITED;
      iris_worklist_push(worklist, child);
    }
    child->count--;
    return;
  }
  child->count++;
  if (visited) {
    child->meta &= ~(uint32_t)IRIS_VISITED;
    iris_worklist_push(worklist, child);
  }
}

static void iris_cell_release(iris_foreign *foreign, iris_release_context *context) {
  iris_cell *cell = (iris_cell *)foreign;
  iris_cell *last = iris_cells[--iris_cell_count];
  iris_cells[cell->index] = last;
  last->index = cell->index;
  iris_release_value(context, iris_from_object(&cell->name->header));
  iris_release_value(context, cell->value);
}

static iris_value *iris_slot(iris_object *object) {
  uint32_t kind = IRIS_KIND(object) & ~(uint32_t)IRIS_VISITED;
  if (kind == IRIS_KIND_REFERENCE) return &((iris_reference *)object)->value;
  if (kind != IRIS_KIND_FOREIGN || ((iris_foreign *)object)->release != iris_cell_release) return NULL;
  return &((iris_cell *)object)->value;
}

static void iris_visit_children(iris_worklist *worklist, iris_object *object, bool subtract) {
  uint64_t count = IRIS_COUNT_FIELD(object);
  iris_value *children;
  switch (IRIS_KIND(object) & ~(uint32_t)IRIS_VISITED) {
  case IRIS_KIND_DATA:
    children = iris_fields(object);
    break;
  case IRIS_KIND_CLOSURE:
    children = ((iris_closure *)object)->captures;
    break;
  case IRIS_KIND_RECORD:
    children = ((iris_record *)object)->values;
    break;
  case IRIS_KIND_ARRAY:
    children = ((iris_array *)object)->elements;
    count = ((iris_array *)object)->length;
    break;
  case IRIS_KIND_REFERENCE:
  case IRIS_KIND_FOREIGN:
    children = iris_slot(object);
    if (children == NULL) return;
    count = 1;
    break;
  default:
    return;
  }
  worklist->words += count;
  for (uint64_t index = 0; index < count; index++) iris_visit_edge(worklist, children[index], subtract);
}

static void iris_restore(iris_worklist *worklist, iris_object *object) {
  object->meta &= ~(uint32_t)IRIS_VISITED;
  iris_worklist_push(worklist, object);
  while (worklist->count > 0) iris_visit_children(worklist, worklist->objects[--worklist->count], false);
}

static bool iris_collect_cells(void) {
  if (iris_cell_count == 0) return false;
  iris_worklist visited = {0};
  for (size_t index = 0; index < iris_cell_count; index++) {
    iris_object *cell = &iris_cells[index]->foreign.header;
    if (cell->count == 0) continue;
    cell->meta |= IRIS_VISITED;
    iris_worklist_push(&visited, cell);
  }
  for (size_t index = 0; index < visited.count; index++) {
    iris_visit_children(&visited, visited.objects[index], true);
  }

  iris_worklist pending = {0};
  for (size_t index = 0; index < visited.count; index++) {
    iris_object *object = visited.objects[index];
    if ((object->meta & IRIS_VISITED) != 0 && object->count != 0) iris_restore(&pending, object);
  }

  iris_worklist garbage = {0};
  for (size_t index = 0; index < visited.count; index++) {
    iris_object *object = visited.objects[index];
    if ((object->meta & IRIS_VISITED) != 0 && iris_slot(object) != NULL) {
      object->count++;
      iris_worklist_push(&garbage, object);
    }
  }
  for (size_t index = 0; index < visited.count; index++) {
    iris_object *object = visited.objects[index];
    if ((object->meta & IRIS_VISITED) != 0) iris_restore(&pending, object);
  }
  size_t work = visited.count + visited.words;

  for (size_t index = 0; index < garbage.count; index++) {
    iris_value *slot = iris_slot(garbage.objects[index]);
    iris_value value = *slot;
    *slot = IRIS_UNIT;
    iris_drop(value);
  }
  for (size_t index = 0; index < garbage.count; index++) iris_drop_object(garbage.objects[index]);
  bool found = garbage.count != 0;
  free(visited.objects);
  free(pending.objects);
  free(garbage.objects);

  size_t growth = work / 16 > IRIS_CELL_LIMIT ? work / 16 : IRIS_CELL_LIMIT;
  iris_cell_threshold = iris_cell_count + (iris_cell_count > growth ? iris_cell_count : growth);
  uint64_t bytes = iris_statistics_live_bytes * 2;
  iris_cell_byte_threshold = bytes > IRIS_CELL_LIMIT_BYTES ? bytes : IRIS_CELL_LIMIT_BYTES;
  return found;
}

iris_object *iris_cell_new(iris_string *name) {
  if (iris_cell_count >= iris_cell_threshold || iris_statistics_live_bytes >= iris_cell_byte_threshold) {
    iris_collect_cells();
  }
  if (iris_cell_count == iris_cell_capacity) {
    iris_cell_capacity = iris_cell_capacity == 0 ? 64 : iris_cell_capacity * 2;
    iris_cells = realloc(iris_cells, iris_cell_capacity * sizeof *iris_cells);
    if (iris_cells == NULL) iris_fail("out of memory");
  }
  iris_cell *cell = (iris_cell *)iris_foreign_new(sizeof(iris_cell), iris_cell_release);
  cell->state = IRIS_CELL_INITIALIZING;
  iris_dup_object(&name->header);
  cell->name = name;
  cell->value = IRIS_UNIT;
  cell->index = iris_cell_count;
  iris_cells[iris_cell_count++] = cell;
  return &cell->foreign.header;
}

iris_value iris_cell_define(iris_object *object, iris_object *initialize) {
  iris_cell *cell = (iris_cell *)object;
  cell->value = iris_from_object(initialize);
  cell->state = IRIS_CELL_SUSPENDED;
  return IRIS_UNIT;
}

iris_value iris_cell_read(iris_object *object) {
  iris_cell *cell = (iris_cell *)object;
  if (cell->state == IRIS_CELL_INITIALIZING) {
    iris_string *suffix = iris_string_from_ascii(" was needed before it finished initializing");
    iris_string *message = iris_string_append(cell->name, suffix);
    iris_string *name = iris_string_from_ascii("ReferenceError");
    iris_value error = iris_error_new(message, name);
    iris_drop_object(&suffix->header);
    iris_drop_object(&message->header);
    iris_drop_object(&name->header);
    iris_throw(error);
  }

  if (cell->state == IRIS_CELL_SUSPENDED) {
    iris_value initialize = cell->value;
    cell->state = IRIS_CELL_INITIALIZING;
    cell->value = IRIS_UNIT;
    cell->value = iris_call_0(initialize);
    cell->state = IRIS_CELL_READY;
  }
  return iris_dup(cell->value);
}

_Noreturn void iris_missing_foreign(const char *name) {
  fflush(stdout);
  fprintf(stderr, "iris: the foreign function %s has no native implementation\n", name);
  exit(70);
}

iris_string *iris_string_new(uint64_t length) {
  iris_string *string = iris_alloc(16 + 2 * length);
  string->header.count = 1;
  string->header.meta = IRIS_META(IRIS_KIND_STRING, 0, 0);
  string->length = length;
  return string;
}

iris_string *iris_string_from_ascii(const char *text) {
  size_t length = strlen(text);
  iris_string *string = iris_string_new(length);
  for (size_t index = 0; index < length; index++) string->units[index] = (unsigned char)text[index];
  return string;
}

static size_t iris_decode_utf8(const unsigned char *bytes, size_t length, size_t index, uint32_t *code) {
  uint32_t value = bytes[index];
  size_t extra = value >= 0xF0 ? 3 : value >= 0xE0 ? 2 : value >= 0xC0 ? 1 : 0;
  if (extra != 0) value &= 0x3F >> extra;
  index++;
  for (size_t position = 0; position < extra && index < length; position++, index++) {
    value = value << 6 | (bytes[index] & 0x3F);
  }
  *code = value;
  return index;
}

static uint64_t iris_utf8_units(const char *text, size_t length, uint16_t units[]) {
  const unsigned char *bytes = (const unsigned char *)text;
  uint64_t unit = 0;
  for (size_t index = 0; index < length;) {
    uint32_t code;
    index = iris_decode_utf8(bytes, length, index, &code);
    if (units == NULL) {
      unit += code >= 0x10000 ? 2 : 1;
    } else if (code >= 0x10000) {
      code -= 0x10000;
      units[unit++] = (uint16_t)(0xD800 | code >> 10);
      units[unit++] = (uint16_t)(0xDC00 | (code & 0x3FF));
    } else {
      units[unit++] = (uint16_t)code;
    }
  }
  return unit;
}

iris_string *iris_string_from_utf8(const char *text, size_t length) {
  iris_string *string = iris_string_new(iris_utf8_units(text, length, NULL));
  iris_utf8_units(text, length, string->units);
  return string;
}

char *iris_string_to_utf8(iris_string *string, size_t *length) {
  char *bytes = malloc(3 * string->length + 1);
  size_t output = 0;
  const uint16_t *units = iris_string_units(string);
  for (uint64_t index = 0; index < string->length; index++) {
    uint32_t code = units[index];
    if (code >= 0xD800 && code <= 0xDBFF && index + 1 < string->length &&
        units[index + 1] >= 0xDC00 && units[index + 1] <= 0xDFFF) {
      code = 0x10000 + ((code - 0xD800) << 10) + (units[index + 1] - 0xDC00);
      index++;
    } else if (code >= 0xD800 && code <= 0xDFFF) {
      code = 0xFFFD;
    }
    if (code < 0x80) {
      bytes[output++] = (char)code;
    } else if (code < 0x800) {
      bytes[output++] = (char)(0xC0 | code >> 6);
      bytes[output++] = (char)(0x80 | (code & 0x3F));
    } else if (code < 0x10000) {
      bytes[output++] = (char)(0xE0 | code >> 12);
      bytes[output++] = (char)(0x80 | (code >> 6 & 0x3F));
      bytes[output++] = (char)(0x80 | (code & 0x3F));
    } else {
      bytes[output++] = (char)(0xF0 | code >> 18);
      bytes[output++] = (char)(0x80 | (code >> 12 & 0x3F));
      bytes[output++] = (char)(0x80 | (code >> 6 & 0x3F));
      bytes[output++] = (char)(0x80 | (code & 0x3F));
    }
  }
  bytes[output] = 0;
  *length = output;
  return bytes;
}

enum { IRIS_STRING_SHARING_MINIMUM = 64, IRIS_STRING_GROWTH_DEPTH = 16 };

static uint32_t iris_string_depth(const iris_string *string) { return IRIS_TAG(&string->header) >> 2; }

static uint32_t iris_string_deeper(const iris_string *string) {
  uint32_t depth = iris_string_depth(string);
  return depth < IRIS_STRING_GROWTH_DEPTH ? depth + 1 : depth;
}

static iris_string_buffer *iris_string_buffer_of(const iris_string *string) {
  if (iris_string_kind(&string->header) != IRIS_STRING_VIEW) return NULL;
  iris_object *owner = ((const iris_string_view *)string)->owner;
  return iris_string_kind(owner) == IRIS_STRING_BUFFER ? (iris_string_buffer *)owner : NULL;
}

static iris_string *iris_string_view_new(iris_object *owner, const uint16_t *units, uint64_t length, uint32_t depth) {
  iris_string_view *view = iris_alloc(sizeof(iris_string_view));
  view->header.count = 1;
  view->header.meta = IRIS_META(IRIS_KIND_STRING, 0, IRIS_STRING_VIEW | depth << 2);
  view->length = length;
  view->units = units;
  view->owner = owner;
  return (iris_string *)view;
}

static iris_string *iris_string_view_share(iris_object *owner, const uint16_t *units, uint64_t length,
                                           uint32_t depth) {
  iris_dup_object(owner);
  return iris_string_view_new(owner, units, length, depth);
}

static bool iris_string_growing(const iris_string *string) {
  return string->header.count == 1 && string->length >= IRIS_STRING_SHARING_MINIMUM &&
         iris_string_depth(string) >= IRIS_STRING_GROWTH_DEPTH;
}

static iris_string *iris_string_grow(const uint16_t *left, uint64_t left_length, const uint16_t *right,
                                     uint64_t right_length, bool forward, uint32_t depth) {
  uint64_t total = left_length + right_length;
  uint64_t capacity = total + total / 2;
  iris_string_buffer *buffer = iris_alloc(sizeof(iris_string_buffer) + 2 * capacity);
  buffer->header.count = 1;
  buffer->header.meta = IRIS_META(IRIS_KIND_STRING, 0, IRIS_STRING_BUFFER);
  buffer->capacity = capacity;
  buffer->start = forward ? 0 : capacity - total;
  buffer->end = buffer->start + total;
  uint16_t *units = buffer->units + buffer->start;
  memcpy(units, left, 2 * left_length);
  memcpy(units + left_length, right, 2 * right_length);
  return iris_string_view_new(&buffer->header, units, total, depth);
}

iris_string *iris_string_append(iris_string *left, iris_string *right) {
  uint64_t total = left->length + right->length;
  const uint16_t *left_units = iris_string_units(left);
  const uint16_t *right_units = iris_string_units(right);
  bool forward = left->length >= right->length;
  uint32_t depth = iris_string_deeper(forward ? left : right);
  if (total >= IRIS_STRING_SHARING_MINIMUM) {
    iris_string_buffer *buffer = iris_string_buffer_of(left);
    if (buffer != NULL && left_units + left->length == buffer->units + buffer->end &&
        buffer->capacity - buffer->end >= right->length) {
      memcpy(buffer->units + buffer->end, right_units, 2 * right->length);
      buffer->end += right->length;
      return iris_string_view_share(&buffer->header, left_units, total, depth);
    }
    buffer = iris_string_buffer_of(right);
    if (buffer != NULL && right_units == buffer->units + buffer->start && buffer->start >= left->length) {
      buffer->start -= left->length;
      memcpy(buffer->units + buffer->start, left_units, 2 * left->length);
      return iris_string_view_share(&buffer->header, buffer->units + buffer->start, total, depth);
    }
    if (iris_string_growing(forward ? left : right)) {
      return iris_string_grow(left_units, left->length, right_units, right->length, forward, depth);
    }
  }

  iris_string *result = iris_string_new(total);
  result->header.meta = IRIS_META(IRIS_KIND_STRING, 0, depth << 2);
  memcpy(result->units, left_units, 2 * left->length);
  memcpy(result->units + left->length, right_units, 2 * right->length);
  return result;
}

iris_string *iris_string_slice(iris_string *string, uint64_t from, uint64_t to) {
  uint64_t length = to > from ? to - from : 0;
  const uint16_t *units = iris_string_units(string) + from;
  if (length >= IRIS_STRING_SHARING_MINIMUM) {
    if (length == string->length) {
      iris_dup_object(&string->header);
      return string;
    }
    bool view = iris_string_kind(&string->header) == IRIS_STRING_VIEW;
    iris_object *owner = view ? ((iris_string_view *)string)->owner : &string->header;
    bool buffer = iris_string_kind(owner) == IRIS_STRING_BUFFER;
    uint64_t extent = buffer ? ((iris_string_buffer *)owner)->capacity : ((iris_string *)owner)->length;
    if (length >= extent / 4) return iris_string_view_share(owner, units, length, 0);
  }
  iris_string *result = iris_string_new(length);
  if (length != 0) memcpy(result->units, units, 2 * length);
  return result;
}

bool iris_string_equal(iris_string *left, iris_string *right) {
  return left->length == right->length &&
         memcmp(iris_string_units(left), iris_string_units(right), 2 * left->length) == 0;
}

int32_t iris_string_compare(iris_string *left, iris_string *right) {
  uint64_t length = left->length < right->length ? left->length : right->length;
  const uint16_t *left_units = iris_string_units(left);
  const uint16_t *right_units = iris_string_units(right);
  for (uint64_t index = 0; index < length; index++) {
    if (left_units[index] != right_units[index]) {
      return left_units[index] < right_units[index] ? -1 : 1;
    }
  }
  return left->length == right->length ? 0 : left->length < right->length ? -1 : 1;
}

iris_array *iris_array_new(uint64_t length) {
  iris_array *array = iris_alloc(16 + 8 * length);
  array->header.count = 1;
  array->header.meta = IRIS_META(IRIS_KIND_ARRAY, 0, 0);
  array->length = length;
  return array;
}

void iris_array_builder_release(iris_array_builder *builder) {
  iris_array *array = builder->array;
  if (array == NULL) return;
  for (uint64_t index = builder->filled; index < array->length; index++) array->elements[index] = IRIS_UNIT;
  iris_drop_object(&array->header);
}

void iris_buffer_push(iris_buffer *buffer, iris_value value) {
  if (buffer->length == buffer->capacity) {
    buffer->capacity = buffer->capacity == 0 ? 8 : buffer->capacity * 2;
    buffer->elements = realloc(buffer->elements, sizeof(iris_value) * buffer->capacity);
    if (buffer->elements == NULL) iris_fail("out of memory");
  }
  buffer->elements[buffer->length++] = value;
}

iris_array *iris_buffer_finish(iris_buffer *buffer) {
  iris_array *result = iris_array_new(buffer->length);
  for (uint64_t index = 0; index < buffer->length; index++) result->elements[index] = buffer->elements[index];
  buffer->length = 0;
  return result;
}

void iris_buffer_release(iris_buffer *buffer) {
  for (uint64_t index = 0; index < buffer->length; index++) iris_drop(buffer->elements[index]);
  free(buffer->elements);
}

void iris_memory_release(void *memory) { free(*(void **)memory); }

int32_t iris_int_mul(int32_t x, int32_t y) {
  double product = (double)x * (double)y;
  return (int32_t)(uint32_t)(uint64_t)(int64_t)product;
}

int32_t iris_int_div(int32_t x, int32_t y) {
  if (y == 0) return 0;
  int64_t numerator = x;
  int64_t magnitude = y < 0 ? -(int64_t)y : (int64_t)y;
  int64_t quotient = numerator / magnitude;
  if (numerator % magnitude != 0 && numerator < 0) quotient--;
  if (y < 0) quotient = -quotient;
  return (int32_t)(uint32_t)(uint64_t)quotient;
}

int32_t iris_int_mod(int32_t x, int32_t y) {
  if (y == 0) return 0;
  int64_t magnitude = y < 0 ? -(int64_t)y : (int64_t)y;
  int64_t remainder = ((int64_t)x % magnitude + magnitude) % magnitude;
  return (int32_t)remainder;
}

extern iris_string *const iris_label_names[];
extern const uint32_t iris_label_count;

static uint64_t iris_mix(uint64_t hash) {
  hash ^= hash >> 33;
  hash *= 0xFF51AFD7ED558CCDull;
  hash ^= hash >> 33;
  hash *= 0xC4CEB9FE1A85EC53ull;
  return hash ^ hash >> 33;
}

static uint64_t iris_units_hash(const uint16_t units[], uint64_t length) {
  uint64_t hash = 0xCBF29CE484222325ull ^ length;
  for (uint64_t index = 0; index < length; index++) hash = (hash ^ units[index]) * 0x100000001B3ull;
  return iris_mix(hash);
}

static iris_string **iris_labels;
static uint64_t *iris_label_hashes;
static uint32_t iris_labels_length;
static uint32_t iris_labels_capacity;
static uint32_t *iris_label_buckets;
static uint32_t iris_label_bucket_mask;

static void iris_label_place(uint32_t label) {
  uint32_t bucket = (uint32_t)iris_label_hashes[label] & iris_label_bucket_mask;
  while (iris_label_buckets[bucket] != UINT32_MAX) bucket = (bucket + 1) & iris_label_bucket_mask;
  iris_label_buckets[bucket] = label;
}

static void iris_label_reserve(uint32_t length) {
  if (length > iris_labels_capacity) {
    iris_labels_capacity = length < 16 ? 16 : length * 2;
    iris_labels = realloc(iris_labels, sizeof(iris_string *) * iris_labels_capacity);
    iris_label_hashes = realloc(iris_label_hashes, sizeof(uint64_t) * iris_labels_capacity);
    if (iris_labels == NULL || iris_label_hashes == NULL) iris_fail("out of memory");
  }
  if (iris_label_buckets != NULL && 2 * (uint64_t)length <= (uint64_t)iris_label_bucket_mask + 1) return;
  uint64_t buckets = 32;
  while (buckets < 2 * (uint64_t)length) buckets *= 2;
  free(iris_label_buckets);
  iris_label_buckets = malloc(sizeof(uint32_t) * buckets);
  if (iris_label_buckets == NULL) iris_fail("out of memory");
  memset(iris_label_buckets, 0xFF, sizeof(uint32_t) * buckets);
  iris_label_bucket_mask = (uint32_t)(buckets - 1);
  for (uint32_t label = 0; label < iris_labels_length; label++) iris_label_place(label);
}

static uint32_t iris_label_add(iris_string *name, uint64_t hash) {
  iris_label_reserve(iris_labels_length + 1);
  uint32_t label = iris_labels_length++;
  iris_labels[label] = name;
  iris_label_hashes[label] = hash;
  iris_label_place(label);
  return label;
}

static uint32_t iris_label_lookup(const uint16_t units[], uint64_t length, uint64_t hash) {
  if (iris_label_buckets == NULL) {
    iris_label_reserve(iris_label_count);
    for (uint32_t label = 0; label < iris_label_count; label++) {
      iris_string *name = iris_label_names[label];
      iris_label_add(name, iris_units_hash(iris_string_units(name), name->length));
    }
  }
  for (uint32_t bucket = (uint32_t)hash & iris_label_bucket_mask;; bucket = (bucket + 1) & iris_label_bucket_mask) {
    uint32_t label = iris_label_buckets[bucket];
    if (label == UINT32_MAX) return UINT32_MAX;
    iris_string *name = iris_labels[label];
    if (iris_label_hashes[label] == hash && name->length == length &&
        memcmp(iris_string_units(name), units, 2 * length) == 0) {
      return label;
    }
  }
}

static iris_string *iris_label_string(uint64_t length) {
  iris_string *string = malloc(sizeof(iris_string) + 2 * length);
  if (string == NULL) iris_fail("out of memory");
  string->header.count = 0;
  string->header.meta = IRIS_META(IRIS_KIND_STRING, 0, 0);
  string->length = length;
  return string;
}

uint32_t iris_label(const char *name) {
  size_t length = strlen(name);
  iris_string *string = iris_label_string(iris_utf8_units(name, length, NULL));
  iris_utf8_units(name, length, string->units);
  uint64_t hash = iris_units_hash(string->units, string->length);
  uint32_t label = iris_label_lookup(string->units, string->length, hash);
  if (label != UINT32_MAX) {
    free(string);
    return label;
  }
  return iris_label_add(string, hash);
}

typedef struct iris_label_memo {
  const iris_string *name;
  uint32_t label;
} iris_label_memo;

static iris_label_memo iris_label_memos[256];

static iris_label_memo *iris_label_memo_of(const iris_string *name) {
  if (name->header.count != 0) return NULL;
  return &iris_label_memos[(uintptr_t)name >> 3 & 255];
}

static uint32_t iris_label_remember(iris_label_memo *memo, const iris_string *name, uint32_t label) {
  if (memo != NULL && label != UINT32_MAX) *memo = (iris_label_memo){.name = name, .label = label};
  return label;
}

uint32_t iris_label_find(const iris_string *name) {
  iris_label_memo *memo = iris_label_memo_of(name);
  if (memo != NULL && memo->name == name) return memo->label;
  const uint16_t *units = iris_string_units(name);
  uint32_t label = iris_label_lookup(units, name->length, iris_units_hash(units, name->length));
  return iris_label_remember(memo, name, label);
}

uint32_t iris_label_intern(iris_string *name) {
  iris_label_memo *memo = iris_label_memo_of(name);
  if (memo != NULL && memo->name == name) return memo->label;
  const uint16_t *units = iris_string_units(name);
  uint64_t hash = iris_units_hash(units, name->length);
  uint32_t label = iris_label_lookup(units, name->length, hash);
  if (label != UINT32_MAX) return iris_label_remember(memo, name, label);
  iris_string *kept = name;
  if (memo == NULL) {
    kept = iris_label_string(name->length);
    memcpy(kept->units, units, 2 * name->length);
  }
  return iris_label_remember(memo, name, iris_label_add(kept, hash));
}

iris_string *iris_label_name(uint32_t label) {
  return label < iris_label_count ? iris_label_names[label] : iris_labels[label];
}

typedef struct iris_shape_bucket {
  uint64_t hash;
  const iris_shape *shape;
} iris_shape_bucket;

static iris_shape_bucket *iris_shape_buckets;
static uint32_t iris_shape_bucket_mask;
static uint32_t iris_shapes_length;

static void iris_shape_place(iris_shape_bucket entry) {
  uint32_t bucket = (uint32_t)entry.hash & iris_shape_bucket_mask;
  while (iris_shape_buckets[bucket].shape != NULL) bucket = (bucket + 1) & iris_shape_bucket_mask;
  iris_shape_buckets[bucket] = entry;
}

static void iris_shape_reserve(void) {
  uint64_t capacity = iris_shape_buckets == NULL ? 0 : (uint64_t)iris_shape_bucket_mask + 1;
  if (2 * ((uint64_t)iris_shapes_length + 1) <= capacity) return;
  iris_shape_bucket *previous = iris_shape_buckets;
  uint64_t buckets = capacity == 0 ? 64 : capacity * 2;
  iris_shape_buckets = calloc(buckets, sizeof(iris_shape_bucket));
  if (iris_shape_buckets == NULL) iris_fail("out of memory");
  iris_shape_bucket_mask = (uint32_t)(buckets - 1);
  for (uint64_t bucket = 0; bucket < capacity; bucket++) {
    if (previous[bucket].shape != NULL) iris_shape_place(previous[bucket]);
  }
  free(previous);
}

static const iris_shape *iris_shape_share(uint32_t count, const uint32_t labels[]) {
  uint64_t hash = count;
  for (uint32_t index = 0; index < 2 * count; index++) hash = (hash ^ labels[index]) * 0x9E3779B97F4A7C15ull;
  hash = iris_mix(hash);
  iris_shape_reserve();

  uint32_t bucket = (uint32_t)hash & iris_shape_bucket_mask;
  for (; iris_shape_buckets[bucket].shape != NULL; bucket = (bucket + 1) & iris_shape_bucket_mask) {
    const iris_shape *shape = iris_shape_buckets[bucket].shape;
    if (iris_shape_buckets[bucket].hash == hash && shape->count == count &&
        memcmp(shape->labels, labels, sizeof(uint32_t) * 2 * count) == 0) {
      return shape;
    }
  }

  iris_shape *shape = malloc(sizeof(iris_shape) + sizeof(uint32_t) * 2 * count);
  if (shape == NULL) iris_fail("out of memory");
  shape->count = count;
  memcpy(shape->labels, labels, sizeof(uint32_t) * 2 * count);
  iris_shape_buckets[bucket] = (iris_shape_bucket){.hash = hash, .shape = shape};
  iris_shapes_length++;
  return shape;
}

const iris_shape *iris_shape_intern(uint32_t count, const uint32_t labels[]) {
  uint32_t *sorted = malloc(sizeof(uint32_t) * (2 * (size_t)count + 1));
  if (sorted == NULL) iris_fail("out of memory");
  for (uint32_t index = 0; index < count; index++) {
    uint32_t slot = index;
    for (; slot > 0 && sorted[slot - 1] > labels[index]; slot--) sorted[slot] = sorted[slot - 1];
    sorted[slot] = labels[index];
    for (uint32_t earlier = 0; earlier < index; earlier++) {
      if (sorted[count + earlier] >= slot) sorted[count + earlier]++;
    }
    sorted[count + index] = slot;
  }

  const iris_shape *shape = iris_shape_share(count, sorted);
  free(sorted);
  return shape;
}

typedef struct iris_transition {
  const iris_shape *from;
  uint32_t label;
  bool insert;
  const iris_shape *to;
} iris_transition;

static iris_transition *iris_transitions;
static uint32_t iris_transition_mask;
static uint32_t iris_transitions_length;

static uint32_t iris_transition_bucket(const iris_shape *from, uint32_t label, bool insert) {
  uint64_t hash = iris_mix((uint64_t)(uintptr_t)from ^ (uint64_t)label << 1 ^ (uint64_t)insert);
  uint32_t bucket = (uint32_t)hash & iris_transition_mask;
  while (iris_transitions[bucket].from != NULL &&
         (iris_transitions[bucket].from != from || iris_transitions[bucket].label != label ||
          iris_transitions[bucket].insert != insert)) {
    bucket = (bucket + 1) & iris_transition_mask;
  }
  return bucket;
}

static void iris_transition_reserve(void) {
  uint64_t capacity = iris_transitions == NULL ? 0 : (uint64_t)iris_transition_mask + 1;
  if (2 * ((uint64_t)iris_transitions_length + 1) <= capacity) return;
  iris_transition *previous = iris_transitions;
  uint64_t buckets = capacity == 0 ? 64 : capacity * 2;
  iris_transitions = calloc(buckets, sizeof(iris_transition));
  if (iris_transitions == NULL) iris_fail("out of memory");
  iris_transition_mask = (uint32_t)(buckets - 1);
  for (uint64_t bucket = 0; bucket < capacity; bucket++) {
    iris_transition entry = previous[bucket];
    if (entry.from != NULL) iris_transitions[iris_transition_bucket(entry.from, entry.label, entry.insert)] = entry;
  }
  free(previous);
}

static const iris_shape *iris_shape_transition(const iris_shape *from, uint32_t label, bool insert) {
  iris_transition_reserve();
  uint32_t bucket = iris_transition_bucket(from, label, insert);
  if (iris_transitions[bucket].from != NULL) return iris_transitions[bucket].to;

  uint32_t position = 0;
  while (position < from->count && from->labels[position] < label) position++;
  bool present = position < from->count && from->labels[position] == label;
  const iris_shape *to = from;
  if (insert != present) {
    uint32_t count = insert ? from->count + 1 : from->count - 1;
    uint32_t *labels = malloc(sizeof(uint32_t) * (2 * (size_t)count + 1));
    if (labels == NULL) iris_fail("out of memory");
    memcpy(labels, from->labels, sizeof(uint32_t) * position);
    if (insert) {
      labels[position] = label;
      memcpy(labels + position + 1, from->labels + position, sizeof(uint32_t) * (from->count - position));
    } else {
      memcpy(labels + position, from->labels + position + 1, sizeof(uint32_t) * (count - position));
    }

    uint32_t length = count;
    for (uint32_t index = 0; index < from->count; index++) {
      uint32_t slot = iris_shape_slot(from, index);
      if (insert) {
        labels[length++] = slot < position ? slot : slot + 1;
      } else if (slot != position) {
        labels[length++] = slot < position ? slot : slot - 1;
      }
    }
    if (insert) labels[length] = position;
    to = iris_shape_share(count, labels);
    free(labels);
  }
  iris_transitions[bucket] = (iris_transition){.from = from, .label = label, .insert = insert, .to = to};
  iris_transitions_length++;
  return to;
}

const iris_shape *iris_shape_insert(const iris_shape *shape, uint32_t label) {
  return iris_shape_transition(shape, label, true);
}

const iris_shape *iris_shape_remove(const iris_shape *shape, uint32_t label) {
  return iris_shape_transition(shape, label, false);
}

uint32_t iris_record_slot(const iris_record *record, uint32_t label) {
  const iris_shape *shape = record->shape;
  uint32_t low = 0;
  uint32_t high = shape->count;
  while (low < high) {
    uint32_t middle = (low + high) / 2;
    if (shape->labels[middle] < label) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }
  return low < shape->count && shape->labels[low] == label ? low : UINT32_MAX;
}

iris_record *iris_record_new(const iris_shape *shape) {
  iris_record *record = iris_alloc(16 + 8 * (uint64_t)shape->count);
  record->header.count = 1;
  record->header.meta = IRIS_META(IRIS_KIND_RECORD, shape->count, 0);
  record->shape = shape;
  for (uint32_t index = 0; index < shape->count; index++) record->values[index] = IRIS_UNIT;
  return record;
}

iris_value iris_record_get(iris_record *record, uint32_t label) {
  const iris_shape *shape = record->shape;
  uint32_t low = 0;
  uint32_t high = shape->count;
  while (low < high) {
    uint32_t middle = (low + high) / 2;
    if (shape->labels[middle] < label) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }
  return record->values[low];
}

iris_record *iris_record_unique(iris_record *record) {
  if (record->header.count == 1) return record;
  uint32_t count = IRIS_COUNT_FIELD(&record->header);
  iris_record *copy = iris_alloc(16 + 8 * (uint64_t)count);
  copy->header.count = 1;
  copy->header.meta = record->header.meta;
  copy->shape = record->shape;
  for (uint32_t index = 0; index < count; index++) copy->values[index] = iris_dup(record->values[index]);
  iris_drop_object(&record->header);
  return copy;
}

iris_record *iris_record_set(iris_record *record, uint32_t label, iris_value value) {
  const iris_shape *shape = record->shape;
  uint32_t position = 0;
  while (position < shape->count && shape->labels[position] < label) position++;
  if (position < shape->count && shape->labels[position] == label) {
    iris_drop(record->values[position]);
    record->values[position] = value;
    return record;
  }

  iris_record *extended = iris_record_new(iris_shape_insert(shape, label));
  memcpy(extended->values, record->values, sizeof(iris_value) * position);
  extended->values[position] = value;
  memcpy(extended->values + position + 1, record->values + position,
         sizeof(iris_value) * (shape->count - position));
  iris_free(&record->header);
  return extended;
}

extern iris_value iris_main(void);

static void iris_report_statistics(void) {
  const char *setting = getenv("IRIS_STATISTICS");
  if (setting == NULL || setting[0] == 0) return;
  fprintf(stderr,
          "allocations=%llu reuses=%llu peak_bytes=%llu immortal_bytes=%llu live_bytes=%llu "
          "live_objects=%llu\n",
          (unsigned long long)iris_statistics_allocations, (unsigned long long)iris_statistics_reuses,
          (unsigned long long)iris_statistics_peak_bytes, (unsigned long long)iris_statistics_immortal_bytes,
          (unsigned long long)iris_statistics_live_bytes, (unsigned long long)iris_statistics_live_objects);
}

typedef struct iris_timer {
  uint64_t id;
  double deadline;
} iris_timer;

typedef struct iris_pending_entry {
  uint64_t key;
  iris_object *action;
} iris_pending_entry;

static iris_timer *iris_timers;
static size_t iris_timer_count;
static size_t iris_timer_capacity;
static iris_timer *iris_immediates;
static size_t iris_immediate_head;
static size_t iris_immediate_count;
static size_t iris_immediate_capacity;
static uint64_t iris_next_timer = 1;

static iris_pending_entry *iris_pending;
static size_t iris_pending_capacity;
static size_t iris_pending_used;
static size_t iris_pending_timers;
static size_t iris_pending_immediates;

#define IRIS_PENDING_EMPTY 0
#define IRIS_PENDING_REMOVED UINT64_MAX
#define IRIS_PENDING_IMMEDIATE ((uint64_t)1 << 63)

static double iris_clock(void) {
  struct timespec now;
  clock_gettime(CLOCK_MONOTONIC, &now);
  return (double)now.tv_sec * 1000.0 + (double)now.tv_nsec / 1000000.0;
}

static size_t iris_pending_slot(uint64_t id) {
  uint64_t mixed = id;
  mixed ^= mixed >> 33;
  mixed *= 0xFF51AFD7ED558CCDull;
  mixed ^= mixed >> 33;
  return (size_t)mixed & (iris_pending_capacity - 1);
}

static void iris_pending_insert(iris_pending_entry entry);

static void iris_pending_grow(void) {
  iris_pending_entry *previous = iris_pending;
  size_t previous_capacity = iris_pending_capacity;
  size_t live = iris_pending_timers + iris_pending_immediates;
  if (previous_capacity == 0) {
    iris_pending_capacity = 64;
  } else if (4 * (live + 1) > previous_capacity) {
    iris_pending_capacity = previous_capacity * 2;
  }
  iris_pending = calloc(iris_pending_capacity, sizeof *iris_pending);
  if (iris_pending == NULL) iris_fail("out of memory");
  iris_pending_used = 0;
  for (size_t index = 0; index < previous_capacity; index++) {
    if (previous[index].key != IRIS_PENDING_EMPTY && previous[index].key != IRIS_PENDING_REMOVED) {
      iris_pending_insert(previous[index]);
    }
  }
  free(previous);
}

static void iris_pending_insert(iris_pending_entry entry) {
  if (2 * (iris_pending_used + 1) > iris_pending_capacity) {
    iris_pending_grow();
  }
  size_t mask = iris_pending_capacity - 1;
  size_t slot = iris_pending_slot(entry.key & ~IRIS_PENDING_IMMEDIATE);
  while (iris_pending[slot].key != IRIS_PENDING_EMPTY) slot = (slot + 1) & mask;
  iris_pending[slot] = entry;
  iris_pending_used++;
}

static iris_pending_entry *iris_pending_find(uint64_t id) {
  if (iris_pending_capacity == 0) {
    return NULL;
  }

  size_t mask = iris_pending_capacity - 1;
  for (size_t slot = iris_pending_slot(id); iris_pending[slot].key != IRIS_PENDING_EMPTY; slot = (slot + 1) & mask) {
    uint64_t key = iris_pending[slot].key;
    if (key != IRIS_PENDING_REMOVED && (key & ~IRIS_PENDING_IMMEDIATE) == id) {
      return &iris_pending[slot];
    }
  }
  return NULL;
}

static iris_object *iris_pending_take(uint64_t id) {
  iris_pending_entry *found = iris_pending_find(id);
  if (found == NULL) {
    return NULL;
  }

  iris_object *action = found->action;
  if (found->key & IRIS_PENDING_IMMEDIATE) {
    iris_pending_immediates--;
  } else {
    iris_pending_timers--;
  }
  *found = (iris_pending_entry){IRIS_PENDING_REMOVED, NULL};
  return action;
}

static bool iris_timer_before(const iris_timer *left, const iris_timer *right) {
  return left->deadline < right->deadline || (left->deadline == right->deadline && left->id < right->id);
}

static void iris_timer_swap(size_t first, size_t second) {
  iris_timer swapped = iris_timers[first];
  iris_timers[first] = iris_timers[second];
  iris_timers[second] = swapped;
}

static void iris_heap_push(iris_timer timer) {
  if (iris_timer_count == iris_timer_capacity) {
    iris_timer_capacity = iris_timer_capacity == 0 ? 16 : iris_timer_capacity * 2;
    iris_timers = realloc(iris_timers, iris_timer_capacity * sizeof *iris_timers);
    if (iris_timers == NULL) iris_fail("out of memory");
  }
  size_t index = iris_timer_count++;
  iris_timers[index] = timer;
  while (index > 0 && iris_timer_before(&iris_timers[index], &iris_timers[(index - 1) / 2])) {
    iris_timer_swap(index, (index - 1) / 2);
    index = (index - 1) / 2;
  }
}

static iris_timer iris_heap_pop(void) {
  iris_timer top = iris_timers[0];
  iris_timers[0] = iris_timers[--iris_timer_count];
  size_t index = 0;
  for (;;) {
    size_t smallest = index;
    size_t left = 2 * index + 1;
    size_t right = left + 1;
    if (left < iris_timer_count && iris_timer_before(&iris_timers[left], &iris_timers[smallest])) smallest = left;
    if (right < iris_timer_count && iris_timer_before(&iris_timers[right], &iris_timers[smallest])) smallest = right;
    if (smallest == index) break;
    iris_timer_swap(index, smallest);
    index = smallest;
  }
  return top;
}

uint64_t iris_timer_start(double milliseconds, bool immediate, iris_object *action) {
  iris_dup_object(action);
  uint64_t id = iris_next_timer++;
  if (immediate) {
    if (iris_immediate_head + iris_immediate_count == iris_immediate_capacity) {
      if (iris_immediate_head > 0) {
        memmove(iris_immediates, iris_immediates + iris_immediate_head, iris_immediate_count * sizeof *iris_immediates);
        iris_immediate_head = 0;
      }
      if (2 * iris_immediate_count >= iris_immediate_capacity) {
        iris_immediate_capacity = iris_immediate_capacity == 0 ? 16 : iris_immediate_capacity * 2;
        iris_immediates = realloc(iris_immediates, iris_immediate_capacity * sizeof *iris_immediates);
        if (iris_immediates == NULL) iris_fail("out of memory");
      }
    }
    iris_immediates[iris_immediate_head + iris_immediate_count++] = (iris_timer){id, 0.0};
    iris_pending_insert((iris_pending_entry){id | IRIS_PENDING_IMMEDIATE, action});
    iris_pending_immediates++;
    return id;
  }

  if (!(milliseconds >= 1.0 && milliseconds <= 2147483647.0)) {
    milliseconds = 1.0;
  }
  iris_heap_push((iris_timer){id, floor(iris_clock()) + trunc(milliseconds)});
  iris_pending_insert((iris_pending_entry){id, action});
  iris_pending_timers++;
  return id;
}

static void iris_heap_compact(void) {
  iris_timer *timers = iris_timers;
  size_t count = iris_timer_count;
  iris_timers = NULL;
  iris_timer_count = 0;
  iris_timer_capacity = 0;
  for (size_t index = 0; index < count; index++) {
    if (iris_pending_find(timers[index].id) != NULL) {
      iris_heap_push(timers[index]);
    }
  }
  free(timers);
}

void iris_timer_cancel(uint64_t timer) {
  iris_object *action = iris_pending_take(timer);
  if (action == NULL) {
    return;
  }

  iris_drop_object(action);
  if (iris_timer_count > 64 && iris_timer_count > 2 * iris_pending_timers) {
    iris_heap_compact();
  }
}

static void iris_run_action(iris_object *action) { iris_drop(iris_call_0(iris_from_object(action))); }

static void iris_settle(iris_timer timer) {
  iris_object *action = iris_pending_take(timer.id);
  if (action != NULL) {
    iris_run_action(action);
  }
}

static void iris_run_event_loop(void) {
  for (;;) {
    double phase = iris_clock();
    while (iris_timer_count > 0 && iris_timers[0].deadline <= phase) {
      iris_settle(iris_heap_pop());
    }

    uint64_t last_immediate = iris_next_timer;
    while (iris_immediate_count > 0 && iris_immediates[iris_immediate_head].id < last_immediate) {
      iris_timer immediate = iris_immediates[iris_immediate_head++];
      iris_immediate_count--;
      iris_settle(immediate);
    }

    if (iris_pending_timers == 0 && iris_pending_immediates == 0) {
      break;
    }

    if (iris_pending_immediates == 0) {
      while (iris_pending_find(iris_timers[0].id) == NULL) {
        iris_heap_pop();
      }
      double wait = iris_timers[0].deadline - iris_clock();
      if (wait > 0) {
        struct timespec duration = {(time_t)(wait / 1000.0), (long)(fmod(wait, 1000.0) * 1000000.0)};
        nanosleep(&duration, NULL);
      }
    }
  }
}

int main(void) {
  iris_value result = iris_main();
  iris_drop(result);
  iris_run_event_loop();
  iris_release_immortal_references();
  while (iris_collect_cells()) continue;
  fflush(stdout);
  iris_report_statistics();
  return 0;
}

void iris_text_push_unit(iris_text *text, uint16_t unit) {
  if (text->length == text->capacity) {
    text->capacity = text->capacity == 0 ? 16 : text->capacity * 2;
    text->units = realloc(text->units, text->capacity * sizeof(uint16_t));
    if (text->units == NULL) iris_fail("out of memory");
  }
  text->units[text->length++] = unit;
}

void iris_text_push_ascii(iris_text *text, const char *ascii) {
  for (const char *cursor = ascii; *cursor != '\0'; cursor++) {
    iris_text_push_unit(text, (unsigned char)*cursor);
  }
}

void iris_text_push_string(iris_text *text, const iris_string *string) {
  const uint16_t *units = iris_string_units(string);
  for (uint64_t index = 0; index < string->length; index++) {
    iris_text_push_unit(text, units[index]);
  }
}

iris_string *iris_text_finish(iris_text *text) {
  iris_string *string = iris_string_new(text->length);
  if (text->length != 0) memcpy(string->units, text->units, text->length * sizeof(uint16_t));
  free(text->units);
  *text = (iris_text){0};
  return string;
}

void iris_text_release(iris_text *text) { free(text->units); }

#define IRIS_POWER_OF_TEN_FIRST_ANCHOR (-293)
#define IRIS_POWER_OF_TEN_ANCHOR_STEP 28

static const uint64_t iris_power_of_ten_anchors[][2] = {
  {0xcc5fc196fefd7d0c, 0x1e53ed49a96272c9},
  {0xce5d73ff402d98e3, 0xfb0a3d212dc81290},
  {0xd0601d8efc57b08b, 0xf13b94daf124da27},
  {0xd267caa862a12d66, 0xd072df63c324fd7c},
  {0xd47487cc8470652b, 0x7647c32000696720},
  {0xd686619ba27255a2, 0xc80a537b0efefebe},
  {0xd89d64d57a607744, 0xe871c7bf077ba8b8},
  {0xdab99e59958885c4, 0xe95fab368e45ecee},
  {0xdcdb1b2798182244, 0xf8e431456cf88e66},
  {0xdf01e85f912e37a3, 0x6b6c46dec52f6689},
  {0xe12e13424bb40e13, 0x2865a5f206b06fba},
  {0xe35fa931a0000000, 0x0000000000000000},
  {0xe596b7b0c643c719, 0x6d9ccd05d0000000},
  {0xe7d34c64a9c85d44, 0x60dbbca87196b617},
  {0xea1575143cf97226, 0xf52d09d71a3293be},
  {0xec5d3fa8ce427aff, 0xa3e51f138ab4cebf},
  {0xeeaaba2e5dbf6784, 0x95ba2a53f983cf39},
  {0xf0fdf2d3f3c30b9f, 0x656d44a2a11c51d6},
  {0xf356f7ebf83552fe, 0x0583f6b8c4124d44},
  {0xf5b5d7ec8acb58a2, 0xae10af696774b1dc},
  {0xf81aa16fdc1b81da, 0xdd94b7868e94050b},
  {0xfa856334878fc150, 0xb14f98f6f0feb952},
  {0xfcf62c1dee382c42, 0x46729e03dd9ed7b6},
};

static int iris_floor_log2_power_of_ten(int exponent) { return (exponent * 1741647) >> 19; }

static unsigned __int128 iris_power_of_ten_significand(int exponent) {
  int offset = exponent - IRIS_POWER_OF_TEN_FIRST_ANCHOR;
  int remaining = offset % IRIS_POWER_OF_TEN_ANCHOR_STEP;
  const uint64_t *anchor = iris_power_of_ten_anchors[offset / IRIS_POWER_OF_TEN_ANCHOR_STEP];
  int shift = iris_floor_log2_power_of_ten(exponent) - iris_floor_log2_power_of_ten(exponent - remaining) - remaining;

  uint64_t power_of_five = 1;
  for (int index = 0; index < remaining; index++) power_of_five *= 5;

  unsigned __int128 low = (unsigned __int128)anchor[1] * power_of_five;
  unsigned __int128 high = (unsigned __int128)anchor[0] * power_of_five + (uint64_t)(low >> 64);
  return ((high << (64 - shift)) | ((uint64_t)low >> shift)) + 1;
}

static uint64_t iris_scale_round_to_odd(unsigned __int128 significand, uint64_t factor) {
  unsigned __int128 low = (unsigned __int128)(uint64_t)significand * factor;
  unsigned __int128 product = (significand >> 64) * factor + (uint64_t)(low >> 64);
  return (uint64_t)(product >> 64) | ((uint64_t)product > 1);
}

static uint64_t iris_shortest_decimal(double value, int *decimal_exponent) {
  uint64_t bits;
  memcpy(&bits, &value, sizeof bits);
  uint64_t fraction = bits & (((uint64_t)1 << 52) - 1);
  int biased_exponent = (int)(bits >> 52) & 0x7ff;
  uint64_t significand = biased_exponent == 0 ? fraction : fraction | (uint64_t)1 << 52;
  int binary_exponent = (biased_exponent == 0 ? 1 : biased_exponent) - 1075;
  bool lower_neighbour_is_closer = fraction == 0 && biased_exponent > 1;

  int exponent = (binary_exponent * 1262611 - (lower_neighbour_is_closer ? 524031 : 0)) >> 22;
  int shift = binary_exponent + iris_floor_log2_power_of_ten(-exponent) + 1;
  unsigned __int128 power = iris_power_of_ten_significand(-exponent);
  uint64_t scaled = iris_scale_round_to_odd(power, (4 * significand) << shift);
  uint64_t lower = iris_scale_round_to_odd(power, (4 * significand - (lower_neighbour_is_closer ? 1 : 2)) << shift);
  uint64_t upper = iris_scale_round_to_odd(power, (4 * significand + 2) << shift);
  if (significand % 2 != 0) {
    lower++;
    upper--;
  }

  uint64_t shorter = scaled / 40;
  bool shorter_below_fits = lower <= 40 * shorter;
  bool shorter_above_fits = 40 * (shorter + 1) <= upper;
  if (shorter != 0 && shorter_below_fits != shorter_above_fits) {
    *decimal_exponent = exponent + 1;
    return shorter + shorter_above_fits;
  }

  *decimal_exponent = exponent;
  uint64_t below = scaled / 4;
  bool below_fits = lower <= 4 * below;
  bool above_fits = 4 * (below + 1) <= upper;
  if (below_fits != above_fits) return below + above_fits;
  uint64_t middle = 4 * below + 2;
  return below + (scaled > middle || (scaled == middle && below % 2 != 0));
}

static int iris_shortest_digits(double value, char *digits) {
  int exponent;
  uint64_t decimal = iris_shortest_decimal(value, &exponent);
  while (decimal % 10 == 0) {
    decimal /= 10;
    exponent++;
  }

  int count = 0;
  for (uint64_t rest = decimal; rest != 0; rest /= 10) count++;
  digits[count] = '\0';
  for (int index = count - 1; index >= 0; index--) {
    digits[index] = (char)('0' + decimal % 10);
    decimal /= 10;
  }
  return count + exponent;
}

iris_string *iris_number_to_string(double value) {
  if (isnan(value)) return iris_string_from_ascii("NaN");
  if (value == 0) return iris_string_from_ascii("0");
  if (isinf(value)) return iris_string_from_ascii(value < 0 ? "-Infinity" : "Infinity");

  char output[64];
  size_t length = 0;
  if (value < 0) {
    output[length++] = '-';
    value = -value;
  }

  char digits[24];
  int point = iris_shortest_digits(value, digits);
  int count = (int)strlen(digits);

  if (count <= point && point <= 21) {
    memcpy(output + length, digits, (size_t)count);
    length += (size_t)count;
    for (int index = count; index < point; index++) output[length++] = '0';
  } else if (0 < point && point <= 21) {
    memcpy(output + length, digits, (size_t)point);
    length += (size_t)point;
    output[length++] = '.';
    memcpy(output + length, digits + point, (size_t)(count - point));
    length += (size_t)(count - point);
  } else if (-6 < point && point <= 0) {
    output[length++] = '0';
    output[length++] = '.';
    for (int index = point; index < 0; index++) output[length++] = '0';
    memcpy(output + length, digits, (size_t)count);
    length += (size_t)count;
  } else {
    output[length++] = digits[0];
    if (count > 1) {
      output[length++] = '.';
      memcpy(output + length, digits + 1, (size_t)(count - 1));
      length += (size_t)(count - 1);
    }
    length += (size_t)snprintf(output + length, sizeof output - length, "e%c%d",
                               point - 1 < 0 ? '-' : '+', abs(point - 1));
  }

  output[length] = '\0';
  return iris_string_from_ascii(output);
}

extern void *const iris_foreign_closure_entries[IRIS_FOREIGN_CLOSURE_ARITY + 1];

iris_closure *iris_closure_new(uint32_t arity, void *code, uint32_t capture_count) {
  if (arity > IRIS_FOREIGN_CLOSURE_ARITY) iris_fail("a foreign closure takes too many arguments");
  iris_closure *closure = iris_alloc(sizeof(iris_closure) + sizeof(iris_value) * (capture_count + 1));
  closure->header.count = 1;
  closure->header.meta = IRIS_META(IRIS_KIND_CLOSURE, capture_count + 1, arity);
  closure->code = iris_foreign_closure_entries[arity];
  closure->captures[0] = IRIS_INTEGER_TAG | (uint64_t)(uintptr_t)code;
  for (uint32_t index = 0; index < capture_count; index++) {
    closure->captures[index + 1] = IRIS_UNIT;
  }
  return closure;
}

static void iris_record_layout_initialize(iris_record_layout *layout, uint32_t count, const char *const names[]) {
  uint32_t *labels = malloc(sizeof(uint32_t) * (count + 1));
  uint32_t *slots = malloc(sizeof(uint32_t) * (count + 1));
  if (labels == NULL || slots == NULL) iris_fail("out of memory");
  for (uint32_t index = 0; index < count; index++) labels[index] = iris_label(names[index]);
  layout->shape = iris_shape_intern(count, labels);
  for (uint32_t index = 0; index < count; index++) slots[index] = iris_shape_slot(layout->shape, index);
  free(labels);
  layout->slots = slots;
}

iris_record *iris_record_build(iris_record_layout *layout, uint32_t count, const char *const names[],
                               const iris_value values[]) {
  if (layout->shape == NULL) iris_record_layout_initialize(layout, count, names);
  iris_record *record = iris_record_new(layout->shape);
  for (uint32_t index = 0; index < count; index++) {
    record->values[layout->slots[index]] = values[index];
  }
  return record;
}
