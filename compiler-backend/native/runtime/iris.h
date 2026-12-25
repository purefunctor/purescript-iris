#ifndef IRIS_H
#define IRIS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef uint64_t iris_value;

#define IRIS_CONSUMED

typedef struct iris_object {
  uint32_t count;
  uint32_t meta;
} iris_object;

typedef struct iris_shape {
  uint32_t count;
  uint32_t labels[];
} iris_shape;

static inline uint32_t iris_shape_slot(const iris_shape *shape, uint32_t position) {
  return shape->labels[shape->count + position];
}

#define IRIS_INTEGER_TAG 0xFFFE000000000000ull
#define IRIS_NUMBER_OFFSET 0x0002000000000000ull
#define IRIS_CANONICAL_NAN 0x7FF8000000000000ull
#define IRIS_UNIT IRIS_INTEGER_TAG

enum {
  IRIS_KIND_DATA = 1,
  IRIS_KIND_CLOSURE = 2,
  IRIS_KIND_RECORD = 3,
  IRIS_KIND_ARRAY = 4,
  IRIS_KIND_STRING = 5,
  IRIS_KIND_REFERENCE = 6,
  IRIS_KIND_FOREIGN = 7,
};

#define IRIS_META(kind, count, tag) ((uint32_t)(kind) | (uint32_t)(count) << 4 | (uint32_t)(tag) << 16)
#define IRIS_KIND(object) ((object)->meta & 0xF)
#define IRIS_COUNT_FIELD(object) (((object)->meta >> 4) & 0xFFF)
#define IRIS_TAG(object) ((object)->meta >> 16)

static inline bool iris_is_object(iris_value value) { return (value >> 49) == 0; }
static inline iris_object *iris_as_object(iris_value value) { return (iris_object *)(uintptr_t)value; }
static inline iris_value iris_from_object(iris_object *object) { return (iris_value)(uintptr_t)object; }
static inline iris_value iris_from_int(int32_t value) { return IRIS_INTEGER_TAG | (uint32_t)value; }
static inline int32_t iris_to_int(iris_value value) { return (int32_t)(uint32_t)value; }
static inline iris_value iris_from_bool(bool value) { return IRIS_INTEGER_TAG | (uint32_t)value; }
static inline bool iris_to_bool(iris_value value) { return (value & 1) != 0; }

static inline iris_value iris_from_number(double value) {
  uint64_t bits;
  __builtin_memcpy(&bits, &value, sizeof bits);
  if (value != value) bits = IRIS_CANONICAL_NAN;
  return bits + IRIS_NUMBER_OFFSET;
}

static inline double iris_to_number(iris_value value) {
  uint64_t bits = value - IRIS_NUMBER_OFFSET;
  double number;
  __builtin_memcpy(&number, &bits, sizeof number);
  return number;
}

static inline iris_value *iris_fields(iris_object *object) { return (iris_value *)(object + 1); }

typedef struct iris_string {
  iris_object header;
  uint64_t length;
  uint16_t units[];
} iris_string;

enum { IRIS_STRING_FLAT = 0, IRIS_STRING_VIEW = 1, IRIS_STRING_BUFFER = 2, IRIS_STRING_KIND_MASK = 3 };

typedef struct iris_string_view {
  iris_object header;
  uint64_t length;
  const uint16_t *units;
  iris_object *owner;
} iris_string_view;

static inline const uint16_t *iris_string_units(const iris_string *string) {
  bool view = string->header.meta & (uint32_t)IRIS_STRING_VIEW << 16;
  return view ? ((const iris_string_view *)string)->units : string->units;
}

typedef struct iris_array {
  iris_object header;
  uint64_t length;
  iris_value elements[];
} iris_array;

static inline uint64_t iris_array_capacity(const iris_array *array) {
  uint32_t exponent = IRIS_TAG(&array->header);
  return exponent == 0 ? array->length : (uint64_t)1 << exponent;
}

typedef struct iris_record {
  iris_object header;
  const iris_shape *shape;
  iris_value values[];
} iris_record;

typedef struct iris_closure {
  iris_object header;
  void *code;
  iris_value captures[];
} iris_closure;

typedef struct iris_release_context iris_release_context;

typedef struct iris_foreign {
  iris_object header;
  void (*release)(struct iris_foreign *foreign, iris_release_context *context);
  uint64_t size;
} iris_foreign;

typedef struct iris_reference {
  iris_object header;
  iris_value value;
} iris_reference;

void *iris_alloc(uint64_t size);
void iris_free(iris_object *object);
void iris_release(iris_object *object);
void iris_make_immortal(iris_value value);
void iris_count_reuse(void);
_Noreturn void iris_fail(const char *message);

iris_value iris_error_new(iris_string *message, iris_string *name);
_Noreturn void iris_throw(iris_value error);
bool iris_try(iris_value (*body)(void *context), void *context, iris_value *result);

static inline void iris_dup_object(iris_object *object) {
  if (object->count != 0) object->count++;
}

static inline void iris_drop_object(iris_object *object) {
  if (object->count == 1) {
    iris_release(object);
  } else if (object->count != 0) {
    object->count--;
  }
}

static inline iris_value iris_dup(iris_value value) {
  if (iris_is_object(value)) iris_dup_object(iris_as_object(value));
  return value;
}

static inline void iris_drop(iris_value value) {
  if (iris_is_object(value)) iris_drop_object(iris_as_object(value));
}

static inline void iris_owned_release(iris_value *owned) { iris_drop(*owned); }

#define IRIS_OWNED __attribute__((cleanup(iris_owned_release))) iris_value

static inline iris_value iris_take(iris_value *owned) {
  iris_value value = *owned;
  *owned = IRIS_UNIT;
  return value;
}

void iris_memory_release(void *memory);

#define IRIS_MEMORY __attribute__((cleanup(iris_memory_release)))

iris_string *iris_string_new(uint64_t length);
iris_string *iris_string_from_utf8(const char *text, size_t length);
iris_string *iris_string_from_ascii(const char *text);
iris_string *iris_string_append(iris_string *left, iris_string *right);
iris_string *iris_string_slice(iris_string *string, uint64_t from, uint64_t to);
bool iris_string_equal(iris_string *left, iris_string *right);
int32_t iris_string_compare(iris_string *left, iris_string *right);
char *iris_string_to_utf8(iris_string *string, size_t *length);

typedef struct iris_text {
  uint16_t *units;
  uint64_t length;
  uint64_t capacity;
} iris_text;

void iris_text_push_unit(iris_text *text, uint16_t unit);
void iris_text_push_ascii(iris_text *text, const char *ascii);
void iris_text_push_string(iris_text *text, const iris_string *string);
iris_string *iris_text_finish(iris_text *text);
void iris_text_release(iris_text *text);

#define IRIS_TEXT __attribute__((cleanup(iris_text_release))) iris_text

iris_string *iris_number_to_string(double value);

iris_array *iris_array_new(uint64_t length);

typedef struct iris_array_builder {
  iris_array *array;
  uint64_t filled;
} iris_array_builder;

void iris_array_builder_release(iris_array_builder *builder);

#define IRIS_ARRAY_BUILDER __attribute__((cleanup(iris_array_builder_release))) iris_array_builder

static inline iris_array_builder iris_array_builder_new(uint64_t length) {
  return (iris_array_builder){iris_array_new(length), 0};
}

static inline void iris_array_builder_push(iris_array_builder *builder, iris_value value) {
  builder->array->elements[builder->filled++] = value;
}

static inline iris_array *iris_array_builder_finish(iris_array_builder *builder) {
  iris_array *array = builder->array;
  builder->array = NULL;
  return array;
}

typedef struct iris_buffer {
  iris_value *elements;
  uint64_t length;
  uint64_t capacity;
} iris_buffer;

void iris_buffer_push(iris_buffer *buffer, iris_value value);
iris_array *iris_buffer_finish(iris_buffer *buffer);
void iris_buffer_release(iris_buffer *buffer);

#define IRIS_BUFFER __attribute__((cleanup(iris_buffer_release))) iris_buffer

uint32_t iris_label(const char *name);
uint32_t iris_label_find(const iris_string *name);
uint32_t iris_label_intern(iris_string *name);
iris_string *iris_label_name(uint32_t label);
const iris_shape *iris_shape_intern(uint32_t count, const uint32_t labels[]);
const iris_shape *iris_shape_insert(const iris_shape *shape, uint32_t label);
const iris_shape *iris_shape_remove(const iris_shape *shape, uint32_t label);
uint32_t iris_record_slot(const iris_record *record, uint32_t label);
iris_record *iris_record_new(const iris_shape *shape);
iris_value iris_record_get(iris_record *record, uint32_t label);
iris_record *iris_record_unique(iris_record *record);
iris_record *iris_record_set(iris_record *record, uint32_t label, iris_value value);

typedef struct iris_record_layout {
  const iris_shape *shape;
  uint32_t *slots;
} iris_record_layout;

iris_record *iris_record_build(iris_record_layout *layout, uint32_t count, const char *const names[],
                               const iris_value values[]);

#define IRIS_FOREIGN_CLOSURE_ARITY 4

iris_closure *iris_closure_new(uint32_t arity, void *code, uint32_t capture_count);

static inline iris_value iris_closure_capture(iris_closure *closure, uint32_t index) {
  return closure->captures[index + 1];
}

static inline void iris_closure_set_capture(iris_closure *closure, uint32_t index, iris_value value) {
  closure->captures[index + 1] = value;
}

iris_value iris_call_0(iris_value function);
iris_value iris_call_1(iris_value function, iris_value argument);
iris_value iris_call_2(iris_value function, iris_value first, iris_value second);
iris_value iris_call_3(iris_value function, iris_value first, iris_value second, iris_value third);

iris_foreign *iris_foreign_new(uint64_t size, void (*release)(iris_foreign *foreign, iris_release_context *context));
void iris_release_value(iris_release_context *context, iris_value value);

uint64_t iris_timer_start(double milliseconds, bool immediate, iris_object *action);
void iris_timer_cancel(uint64_t timer);

#endif
