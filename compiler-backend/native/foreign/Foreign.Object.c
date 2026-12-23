#include "Foreign.Object.h"

static iris_value object_open(iris_value value) {
  iris_object *object = iris_as_object(value);
  if (IRIS_KIND(object) != IRIS_KIND_RECORD) return iris_dup(value);

  iris_record *record = (iris_record *)object;
  iris_value opened = object_empty();
  for (uint32_t index = 0; index < record->shape->count; index++) {
    uint32_t slot = iris_shape_slot(record->shape, index);
    object_insert(opened, iris_label_name(record->shape->labels[slot]), iris_dup(record->values[slot]));
  }
  return opened;
}

static iris_value object_thaw(iris_value value) { return object_copy(value); }

iris_value Foreign_Object__empty(void) { return object_empty(); }

iris_value Foreign_Object__runST(iris_value action) {
  return iris_call_0(iris_dup(action));
}

static iris_value object_map(iris_value value, iris_object *function) {
  iris_array *source = object_entries(value);
  IRIS_ARRAY_BUILDER entries = iris_array_builder_new(source->length);
  for (uint64_t position = 0; position < source->length / 2; position++) {
    iris_array_builder_push(&entries, iris_dup(source->elements[2 * position]));
    iris_dup_object(function);
    iris_value item = iris_dup(source->elements[2 * position + 1]);
    iris_array_builder_push(&entries, iris_call_1(iris_from_object(function), item));
  }
  return object_build(iris_array_builder_finish(&entries), object_integers(value));
}

static iris_value object_map_with_key(iris_value value, iris_object *function) {
  iris_array *source = object_entries(value);
  IRIS_ARRAY_BUILDER entries = iris_array_builder_new(source->length);
  for (uint64_t position = 0; position < source->length / 2; position++) {
    iris_array_builder_push(&entries, iris_dup(source->elements[2 * position]));
    iris_value item = apply_key_value(function, entry_key(source, position), entry_value(source, position));
    iris_array_builder_push(&entries, item);
  }
  return object_build(iris_array_builder_finish(&entries), object_integers(value));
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
    iris_dup_object(bind);
    iris_value partial = iris_call_1(iris_from_object(bind), accumulator);
    iris_closure *step = iris_closure_new(1, (void *)fold_step, 3);
    iris_dup_object(function);
    iris_closure_set_capture(step, 0, iris_from_object(function));
    iris_closure_set_capture(step, 1, iris_dup(entries->elements[2 * position]));
    iris_closure_set_capture(step, 2, iris_dup(entries->elements[2 * position + 1]));
    accumulator = iris_call_1(partial, iris_from_object(&step->header));
  }
  return accumulator;
}

static iris_object fold_stop = {0};

static iris_value object_fold_short_circuit(iris_value value, iris_value initial, iris_object *function,
                                         iris_object *from_maybe) {
  iris_array *entries = object_entries(value);
  IRIS_OWNED accumulator = iris_dup(initial);
  for (uint64_t position = 0; position < entries->length / 2; position++) {
    iris_dup_object(function);
    iris_value partial = iris_call_1(iris_from_object(function), iris_dup(accumulator));
    partial = iris_call_1(partial, iris_dup(entries->elements[2 * position]));
    iris_value maybe = iris_call_1(partial, iris_dup(entries->elements[2 * position + 1]));
    iris_dup_object(from_maybe);
    iris_value choose = iris_call_1(iris_from_object(from_maybe), iris_from_object(&fold_stop));
    iris_value result = iris_call_1(choose, maybe);
    if (result == iris_from_object(&fold_stop)) {
      return iris_take(&accumulator);
    }

    iris_drop(accumulator);
    accumulator = result;
  }
  return iris_take(&accumulator);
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
  IRIS_OWNED opened = object_open(input);
  return object_thaw(opened);
}

iris_value Foreign_Object___fmapObject(iris_value input, iris_object *function) {
  IRIS_OWNED opened = object_open(input);
  return object_map(opened, function);
}

iris_value Foreign_Object___mapWithKey(iris_value input, iris_object *function) {
  IRIS_OWNED opened = object_open(input);
  return object_map_with_key(opened, function);
}

iris_value Foreign_Object___foldM(iris_object *bind, iris_object *function, iris_value initial, iris_value input) {
  IRIS_OWNED opened = object_open(input);
  return object_fold_monadic(bind, function, initial, opened);
}

iris_value Foreign_Object___foldSCObject(iris_value input, iris_value initial, iris_object *function, iris_value from_maybe) {
  IRIS_OWNED opened = object_open(input);
  return object_fold_short_circuit(opened, initial, function, iris_as_object(from_maybe));
}

bool Foreign_Object__all(iris_object *function, iris_value input) {
  IRIS_OWNED opened = object_open(input);
  return object_all(function, opened);
}

int32_t Foreign_Object__size(iris_value input) {
  IRIS_OWNED opened = object_open(input);
  return object_count(opened);
}

iris_value Foreign_Object___lookup(iris_value nothing, iris_object *just, iris_string *key, iris_value input) {
  IRIS_OWNED opened = object_open(input);
  return object_lookup(nothing, just, key, opened);
}

iris_object *Foreign_Object___lookupST(iris_value nothing, iris_object *just, iris_string *key, iris_value input) {
  IRIS_OWNED opened = object_open(input);
  return object_lookup_action(nothing, just, key, opened);
}

iris_array *Foreign_Object__toArrayWithKey(iris_object *function, iris_value input) {
  IRIS_OWNED opened = object_open(input);
  return object_to_array_with_key(function, opened);
}

iris_array *Foreign_Object__keys(iris_value input) {
  IRIS_OWNED opened = object_open(input);
  return object_keys(opened);
}

iris_value Foreign_Object_Unsafe__unsafeIndex(iris_value input, iris_string *key) {
  IRIS_OWNED opened = object_open(input);
  return object_unsafe_index(opened, key);
}
