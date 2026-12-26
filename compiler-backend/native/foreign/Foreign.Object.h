#pragma once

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
  const uint16_t *units = iris_string_units(key);
  uint64_t hash = 1469598103934665603u;
  for (uint64_t index = 0; index < key->length; index++) {
    hash ^= units[index];
    hash *= 1099511628211u;
  }
  return hash;
}

static bool key_equal(const iris_string *left, const iris_string *right) {
  const uint16_t *left_units = iris_string_units(left);
  const uint16_t *right_units = iris_string_units(right);
  return left->length == right->length && memcmp(left_units, right_units, sizeof(uint16_t) * left->length) == 0;
}

static bool array_index_key(const iris_string *key, uint32_t *number) {
  const uint16_t *units = iris_string_units(key);
  if (key->length == 0 || key->length > 10) return false;
  if (key->length > 1 && units[0] == '0') return false;

  uint64_t value = 0;
  for (uint64_t index = 0; index < key->length; index++) {
    uint16_t unit = units[index];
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

static iris_value apply_key_value(iris_object *function, iris_string *key, iris_value value) {
  iris_dup_object(function);
  iris_dup_object(&key->header);
  iris_value partial = iris_call_1(iris_from_object(function), iris_from_object(&key->header));
  return iris_call_1(partial, iris_dup(value));
}

static iris_value object_lookup(iris_value nothing, iris_object *just, iris_string *key, iris_value value) {
  uint64_t position = lookup_position(value, key);
  if (position == UINT64_MAX) return iris_dup(nothing);
  iris_dup_object(just);
  return iris_call_1(iris_from_object(just), iris_dup(entry_value(object_of(value)->entries, position)));
}

static iris_array *object_to_array_with_key(iris_object *function, iris_value value) {
  iris_array *entries = object_entries(value);
  uint64_t size = entries->length / 2;
  IRIS_ARRAY_BUILDER result = iris_array_builder_new(size);
  for (uint64_t position = 0; position < size; position++) {
    iris_value item = apply_key_value(function, entry_key(entries, position), entry_value(entries, position));
    iris_array_builder_push(&result, item);
  }
  return iris_array_builder_finish(&result);
}
