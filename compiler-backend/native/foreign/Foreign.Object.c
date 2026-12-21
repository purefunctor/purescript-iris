#include "iris.h"

#include <stdlib.h>
#include <string.h>

typedef struct object_state {
  iris_foreign foreign;
  iris_array *entries;
  iris_array *index;
  uint64_t integers;
  uint64_t holes;
  bool ordered;
} object_state;

#define TOMBSTONE (-1)

static object_state *object_of(iris_value value) { return (object_state *)iris_as_object(value); }

static uint64_t object_size(iris_value value) { return object_of(value)->entries->length / 2 - object_of(value)->holes; }

static iris_string *entry_key(iris_array *entries, uint64_t position) {
  return (iris_string *)iris_as_object(entries->elements[2 * position]);
}

static iris_value entry_value(iris_array *entries, uint64_t position) { return entries->elements[2 * position + 1]; }

static bool entry_live(iris_array *entries, uint64_t position) { return entries->elements[2 * position] != IRIS_UNIT; }

static uint64_t key_hash(const iris_string *key) {
  uint64_t hash = 1469598103934665603u;
  for (uint64_t index = 0; index < key->length; index++) {
    hash ^= key->units[index];
    hash *= 1099511628211u;
  }
  return hash;
}

static bool key_equal(const iris_string *left, const iris_string *right) {
  return left->length == right->length && memcmp(left->units, right->units, sizeof(uint16_t) * left->length) == 0;
}

static bool array_index_key(const iris_string *key, uint32_t *number) {
  if (key->length == 0 || key->length > 10) return false;
  if (key->length > 1 && key->units[0] == '0') return false;

  uint64_t value = 0;
  for (uint64_t index = 0; index < key->length; index++) {
    uint16_t unit = key->units[index];
    if (unit < '0' || unit > '9') return false;
    value = value * 10 + (unit - '0');
  }
  if (value >= 4294967295u) return false;

  *number = (uint32_t)value;
  return true;
}

static iris_array *index_new(uint64_t size) {
  uint64_t capacity = 8;
  while (capacity < 2 * size) capacity *= 2;
  iris_array *index = iris_array_new(capacity);
  for (uint64_t slot = 0; slot < capacity; slot++) index->elements[slot] = iris_from_int(0);
  return index;
}

static void index_insert(iris_array *index, const iris_string *key, uint64_t position) {
  uint64_t mask = index->length - 1;
  uint64_t slot = key_hash(key) & mask;
  while (iris_to_int(index->elements[slot]) != 0) slot = (slot + 1) & mask;
  index->elements[slot] = iris_from_int((int32_t)(position + 1));
}

static uint64_t lookup_slot(iris_value value, const iris_string *key) {
  iris_array *entries = object_of(value)->entries;
  iris_array *index = object_of(value)->index;
  uint64_t mask = index->length - 1;
  uint64_t slot = key_hash(key) & mask;
  for (;;) {
    int32_t stored = iris_to_int(index->elements[slot]);
    if (stored == 0) {
      return UINT64_MAX;
    }
    if (stored != TOMBSTONE && key_equal(entry_key(entries, (uint64_t)stored - 1), key)) {
      return slot;
    }
    slot = (slot + 1) & mask;
  }
}

static uint64_t lookup_position(iris_value value, const iris_string *key) {
  uint64_t slot = lookup_slot(value, key);
  if (slot == UINT64_MAX) {
    return UINT64_MAX;
  }
  return (uint64_t)iris_to_int(object_of(value)->index->elements[slot]) - 1;
}

static void rebuild_index(iris_value value) {
  object_state *state = object_of(value);
  uint64_t count = state->entries->length / 2;
  iris_array *index = index_new(count);
  for (uint64_t position = 0; position < count; position++) {
    if (entry_live(state->entries, position)) {
      index_insert(index, entry_key(state->entries, position), position);
    }
  }
  iris_drop_object(&state->index->header);
  state->index = index;
}

typedef struct integer_entry {
  uint32_t number;
  uint64_t position;
} integer_entry;

static int integer_entry_compare(const void *left, const void *right) {
  uint32_t first = ((const integer_entry *)left)->number;
  uint32_t second = ((const integer_entry *)right)->number;
  return (first > second) - (first < second);
}

static void object_normalize(iris_value value) {
  object_state *state = object_of(value);
  if (state->ordered && state->holes == 0) {
    return;
  }

  iris_array *source = state->entries;
  uint64_t count = source->length / 2;
  integer_entry *integers = malloc((count + 1) * sizeof *integers);
  if (integers == NULL) {
    iris_fail("out of memory");
  }

  uint64_t integer_count = 0;
  for (uint64_t position = 0; position < count; position++) {
    uint32_t number;
    if (entry_live(source, position) && array_index_key(entry_key(source, position), &number)) {
      integers[integer_count++] = (integer_entry){number, position};
    }
  }
  qsort(integers, integer_count, sizeof *integers, integer_entry_compare);

  iris_array *entries = iris_array_new(2 * (count - state->holes));
  uint64_t target = 0;
  for (uint64_t index = 0; index < integer_count; index++) {
    uint64_t position = integers[index].position;
    entries->elements[2 * target] = source->elements[2 * position];
    entries->elements[2 * target + 1] = source->elements[2 * position + 1];
    source->elements[2 * position] = IRIS_UNIT;
    target++;
  }
  for (uint64_t position = 0; position < count; position++) {
    if (entry_live(source, position)) {
      entries->elements[2 * target] = source->elements[2 * position];
      entries->elements[2 * target + 1] = source->elements[2 * position + 1];
      target++;
    }
  }
  free(integers);

  iris_free(&source->header);
  state->entries = entries;
  state->integers = integer_count;
  state->holes = 0;
  state->ordered = true;
  rebuild_index(value);
}

static iris_array *object_entries(iris_value value) {
  object_normalize(value);
  return object_of(value)->entries;
}

static uint64_t object_integers(iris_value value) {
  object_normalize(value);
  return object_of(value)->integers;
}

static void object_release(iris_foreign *foreign, iris_release_context *context) {
  object_state *state = (object_state *)foreign;
  iris_release_value(context, iris_from_object(&state->entries->header));
  iris_release_value(context, iris_from_object(&state->index->header));
}

static iris_value object_build(iris_array *entries, uint64_t integers) {
  object_state *state = (object_state *)iris_foreign_new(sizeof(object_state), object_release);
  state->entries = entries;
  state->index = index_new(0);
  state->integers = integers;
  state->holes = 0;
  state->ordered = true;
  iris_value value = iris_from_object(&state->foreign.header);
  rebuild_index(value);
  return value;
}

static iris_value object_empty(void) { return object_build(iris_array_new(0), 0); }

static iris_value object_copy(iris_value value) {
  iris_array *source = object_entries(value);
  iris_array *entries = iris_array_new(source->length);
  for (uint64_t index = 0; index < source->length; index++) entries->elements[index] = iris_dup(source->elements[index]);
  return object_build(entries, object_integers(value));
}

static iris_array *entries_reserve(iris_value value, uint64_t needed) {
  object_state *state = object_of(value);
  iris_array *source = state->entries;
  if (IRIS_TAG(&source->header) != 0 && iris_array_capacity(source) >= needed) return source;

  uint32_t exponent = 3;
  while (((uint64_t)1 << exponent) < needed) exponent++;
  iris_array *entries = iris_alloc(16 + ((uint64_t)8 << exponent));
  entries->header.count = 1;
  entries->header.meta = IRIS_META(IRIS_KIND_ARRAY, 0, exponent);
  entries->length = source->length;
  memcpy(entries->elements, source->elements, sizeof(iris_value) * source->length);
  iris_free(&source->header);
  state->entries = entries;
  return entries;
}

static bool appends_in_order(object_state *state, bool integer, uint32_t number) {
  if (!state->ordered || state->holes != 0) {
    return false;
  }

  if (!integer) {
    return true;
  }

  uint64_t size = state->entries->length / 2;
  if (state->integers != size) {
    return false;
  }

  uint32_t last;
  return size == 0 || (array_index_key(entry_key(state->entries, size - 1), &last) && last < number);
}

static void object_insert(iris_value value, iris_string *key, iris_value item) {
  uint64_t existing = lookup_position(value, key);
  if (existing != UINT64_MAX) {
    iris_array *entries = object_of(value)->entries;
    iris_value previous = entries->elements[2 * existing + 1];
    entries->elements[2 * existing + 1] = item;
    iris_drop(previous);
    return;
  }

  object_state *state = object_of(value);
  uint32_t number = 0;
  bool integer = array_index_key(key, &number);
  if (appends_in_order(state, integer, number)) {
    state->integers += integer ? 1 : 0;
  } else {
    state->ordered = false;
  }

  uint64_t position = state->entries->length / 2;
  iris_array *entries = entries_reserve(value, 2 * (position + 1));
  iris_dup_object(&key->header);
  entries->elements[2 * position] = iris_from_object(&key->header);
  entries->elements[2 * position + 1] = item;
  entries->length = 2 * (position + 1);

  if (position + 1 <= state->index->length / 2) {
    index_insert(state->index, key, position);
  } else if (state->holes > 0) {
    object_normalize(value);
  } else {
    rebuild_index(value);
  }
}

static void object_remove(iris_value value, iris_string *key) {
  uint64_t slot = lookup_slot(value, key);
  if (slot == UINT64_MAX) return;

  object_state *state = object_of(value);
  uint64_t position = (uint64_t)iris_to_int(state->index->elements[slot]) - 1;
  iris_value removed_key = state->entries->elements[2 * position];
  iris_value removed_value = state->entries->elements[2 * position + 1];
  state->entries->elements[2 * position] = IRIS_UNIT;
  state->entries->elements[2 * position + 1] = IRIS_UNIT;
  state->index->elements[slot] = iris_from_int(TOMBSTONE);
  state->holes++;
  state->ordered = false;
  iris_drop(removed_key);
  iris_drop(removed_value);

  if (state->holes > 8 && state->holes > object_size(value)) {
    object_normalize(value);
  }
}

static iris_value object_open(iris_value value) {
  iris_object *object = iris_as_object(value);
  if (IRIS_KIND(object) != IRIS_KIND_RECORD) return iris_dup(value);

  iris_record *record = (iris_record *)object;
  iris_value opened = object_empty();
  for (uint32_t index = 0; index < record->shape->count; index++) {
    iris_string *key = iris_string_from_utf8(iris_label_name(record->shape->labels[index]),
                                             strlen(iris_label_name(record->shape->labels[index])));
    object_insert(opened, key, iris_dup(record->values[index]));
    iris_drop_object(&key->header);
  }
  return opened;
}

static iris_value apply_key_value(iris_object *function, iris_string *key, iris_value value) {
  iris_dup_object(function);
  iris_dup_object(&key->header);
  iris_value partial = iris_call_1(iris_from_object(function), iris_from_object(&key->header));
  return iris_call_1(partial, iris_dup(value));
}

static iris_value object_thaw(iris_value value) { return object_copy(value); }

iris_value Foreign_Object__empty(void) { return object_empty(); }

iris_value Foreign_Object__runST(iris_object *action) {
  iris_dup_object(action);
  return iris_call_0(iris_from_object(action));
}

static iris_value object_map(iris_value value, iris_object *function) {
  iris_array *source = object_entries(value);
  iris_array *entries = iris_array_new(source->length);
  for (uint64_t position = 0; position < source->length / 2; position++) {
    entries->elements[2 * position] = iris_dup(source->elements[2 * position]);
    iris_dup_object(function);
    entries->elements[2 * position + 1] =
        iris_call_1(iris_from_object(function), iris_dup(source->elements[2 * position + 1]));
  }
  return object_build(entries, object_integers(value));
}

static iris_value object_map_with_key(iris_value value, iris_object *function) {
  iris_array *source = object_entries(value);
  iris_array *entries = iris_array_new(source->length);
  for (uint64_t position = 0; position < source->length / 2; position++) {
    entries->elements[2 * position] = iris_dup(source->elements[2 * position]);
    entries->elements[2 * position + 1] =
        apply_key_value(function, entry_key(source, position), entry_value(source, position));
  }
  return object_build(entries, object_integers(value));
}

static iris_value fold_step(iris_closure *self, iris_value accumulator) {
  iris_object *function = iris_as_object(iris_closure_capture(self, 0));
  iris_dup_object(function);
  iris_value partial = iris_call_1(iris_from_object(function), iris_dup(accumulator));
  partial = iris_call_1(partial, iris_dup(iris_closure_capture(self, 1)));
  return iris_call_1(partial, iris_dup(iris_closure_capture(self, 2)));
}

static iris_value object_fold_monadic(iris_object *bind, iris_object *function, iris_value initial, iris_value value) {
  iris_array *entries = object_entries(value);
  iris_value accumulator = iris_dup(initial);
  for (uint64_t position = 0; position < entries->length / 2; position++) {
    iris_closure *step = iris_closure_new(1, (void *)fold_step, 3);
    iris_dup_object(function);
    iris_closure_set_capture(step, 0, iris_from_object(function));
    iris_closure_set_capture(step, 1, iris_dup(entries->elements[2 * position]));
    iris_closure_set_capture(step, 2, iris_dup(entries->elements[2 * position + 1]));
    iris_dup_object(bind);
    iris_value partial = iris_call_1(iris_from_object(bind), accumulator);
    accumulator = iris_call_1(partial, iris_from_object(&step->header));
  }
  return accumulator;
}

static iris_object fold_stop = {0};

static iris_value object_fold_short_circuit(iris_value value, iris_value initial, iris_object *function,
                                         iris_object *from_maybe) {
  iris_array *entries = object_entries(value);
  iris_value accumulator = iris_dup(initial);
  for (uint64_t position = 0; position < entries->length / 2; position++) {
    iris_dup_object(function);
    iris_value partial = iris_call_1(iris_from_object(function), iris_dup(accumulator));
    partial = iris_call_1(partial, iris_dup(entries->elements[2 * position]));
    iris_value maybe = iris_call_1(partial, iris_dup(entries->elements[2 * position + 1]));
    iris_dup_object(from_maybe);
    iris_value choose = iris_call_1(iris_from_object(from_maybe), iris_from_object(&fold_stop));
    iris_value result = iris_call_1(choose, maybe);
    if (result == iris_from_object(&fold_stop)) {
      return accumulator;
    }

    iris_drop(accumulator);
    accumulator = result;
  }
  return accumulator;
}

static bool object_all(iris_object *function, iris_value value) {
  iris_array *entries = object_entries(value);
  for (uint64_t position = 0; position < entries->length / 2; position++) {
    iris_value result = apply_key_value(function, entry_key(entries, position), entry_value(entries, position));
    if (!iris_to_bool(result)) return false;
  }
  return true;
}

static int32_t object_count(iris_value value) { return (int32_t)object_size(value); }

static iris_value object_lookup(iris_value nothing, iris_object *just, iris_string *key, iris_value value) {
  uint64_t position = lookup_position(value, key);
  if (position == UINT64_MAX) return iris_dup(nothing);
  iris_dup_object(just);
  return iris_call_1(iris_from_object(just), iris_dup(entry_value(object_of(value)->entries, position)));
}

static iris_value lookup_action(iris_closure *self) {
  iris_object *just = iris_as_object(iris_closure_capture(self, 1));
  iris_string *key = (iris_string *)iris_as_object(iris_closure_capture(self, 2));
  return object_lookup(iris_closure_capture(self, 0), just, key, iris_closure_capture(self, 3));
}

static iris_object *object_lookup_action(iris_value nothing, iris_object *just, iris_string *key, iris_value value) {
  iris_closure *action = iris_closure_new(0, (void *)lookup_action, 4);
  iris_closure_set_capture(action, 0, iris_dup(nothing));
  iris_dup_object(just);
  iris_closure_set_capture(action, 1, iris_from_object(just));
  iris_dup_object(&key->header);
  iris_closure_set_capture(action, 2, iris_from_object(&key->header));
  iris_closure_set_capture(action, 3, iris_dup(value));
  return &action->header;
}

static iris_array *object_to_array_with_key(iris_object *function, iris_value value) {
  iris_array *entries = object_entries(value);
  uint64_t size = entries->length / 2;
  iris_array *result = iris_array_new(size);
  for (uint64_t position = 0; position < size; position++) {
    result->elements[position] = apply_key_value(function, entry_key(entries, position), entry_value(entries, position));
  }
  return result;
}

static iris_array *object_keys(iris_value value) {
  iris_array *entries = object_entries(value);
  uint64_t size = entries->length / 2;
  iris_array *result = iris_array_new(size);
  for (uint64_t position = 0; position < size; position++) result->elements[position] = iris_dup(entries->elements[2 * position]);
  return result;
}

iris_value Foreign_Object_ST__new(void) { return object_empty(); }

iris_value Foreign_Object_ST__peekImpl(iris_object *just, iris_value nothing, iris_string *key, iris_value value) {
  return object_lookup(nothing, just, key, value);
}

iris_value Foreign_Object_ST__poke(iris_string *key, iris_value item, iris_value value) {
  object_insert(value, key, iris_dup(item));
  return iris_dup(value);
}

iris_value Foreign_Object_ST__delete(iris_string *key, iris_value value) {
  object_remove(value, key);
  return iris_dup(value);
}

static iris_value object_unsafe_index(iris_value value, iris_string *key) {
  uint64_t position = lookup_position(value, key);
  if (position == UINT64_MAX) return IRIS_UNIT;
  return iris_dup(entry_value(object_of(value)->entries, position));
}

iris_value Foreign_Object_ST_Unsafe__unsafeFreeze(iris_value value) { return iris_dup(value); }

iris_value Foreign_Object___copyST(iris_value input) {
  iris_value opened = object_open(input);
  iris_value result = object_thaw(opened);
  iris_drop(opened);
  return result;
}

iris_value Foreign_Object___fmapObject(iris_value input, iris_object *function) {
  iris_value opened = object_open(input);
  iris_value result = object_map(opened, function);
  iris_drop(opened);
  return result;
}

iris_value Foreign_Object___mapWithKey(iris_value input, iris_object *function) {
  iris_value opened = object_open(input);
  iris_value result = object_map_with_key(opened, function);
  iris_drop(opened);
  return result;
}

iris_value Foreign_Object___foldM(iris_object *bind, iris_object *function, iris_value initial, iris_value input) {
  iris_value opened = object_open(input);
  iris_value result = object_fold_monadic(bind, function, initial, opened);
  iris_drop(opened);
  return result;
}

iris_value Foreign_Object___foldSCObject(iris_value input, iris_value initial, iris_object *function, iris_object *from_maybe) {
  iris_value opened = object_open(input);
  iris_value result = object_fold_short_circuit(opened, initial, function, from_maybe);
  iris_drop(opened);
  return result;
}

bool Foreign_Object__all(iris_object *function, iris_value input) {
  iris_value opened = object_open(input);
  bool result = object_all(function, opened);
  iris_drop(opened);
  return result;
}

int32_t Foreign_Object__size(iris_value input) {
  iris_value opened = object_open(input);
  int32_t result = object_count(opened);
  iris_drop(opened);
  return result;
}

iris_value Foreign_Object___lookup(iris_value nothing, iris_object *just, iris_string *key, iris_value input) {
  iris_value opened = object_open(input);
  iris_value result = object_lookup(nothing, just, key, opened);
  iris_drop(opened);
  return result;
}

iris_object *Foreign_Object___lookupST(iris_value nothing, iris_object *just, iris_string *key, iris_value input) {
  iris_value opened = object_open(input);
  iris_object *result = object_lookup_action(nothing, just, key, opened);
  iris_drop(opened);
  return result;
}

iris_array *Foreign_Object__toArrayWithKey(iris_object *function, iris_value input) {
  iris_value opened = object_open(input);
  iris_array *result = object_to_array_with_key(function, opened);
  iris_drop(opened);
  return result;
}

iris_array *Foreign_Object__keys(iris_value input) {
  iris_value opened = object_open(input);
  iris_array *result = object_keys(opened);
  iris_drop(opened);
  return result;
}

iris_value Foreign_Object_Unsafe__unsafeIndex(iris_value input, iris_string *key) {
  iris_value opened = object_open(input);
  iris_value result = object_unsafe_index(opened, key);
  iris_drop(opened);
  return result;
}
