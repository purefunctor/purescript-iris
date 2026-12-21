#include "iris.h"

#include <stdlib.h>

static iris_object *st_array(iris_value value) { return iris_as_object(value); }

static iris_array *st_buffer(iris_value value) { return (iris_array *)iris_as_object(iris_fields(st_array(value))[0]); }

static uint64_t st_length(iris_value value) { return (uint64_t)iris_to_int(iris_fields(st_array(value))[1]); }

static void st_set_length(iris_value value, uint64_t length) {
  iris_fields(st_array(value))[1] = iris_from_int((int32_t)length);
}

static iris_value st_wrap(iris_array *buffer, uint64_t length) {
  iris_object *object = iris_alloc(sizeof(iris_object) + 2 * sizeof(iris_value));
  object->count = 1;
  object->meta = IRIS_META(IRIS_KIND_DATA, 2, 0);
  iris_fields(object)[0] = iris_from_object(&buffer->header);
  iris_fields(object)[1] = iris_from_int((int32_t)length);
  return iris_from_object(object);
}

static iris_array *st_copy(iris_value value, uint64_t capacity) {
  iris_array *buffer = st_buffer(value);
  uint64_t length = st_length(value);
  iris_array *copy = iris_array_new(capacity);
  for (uint64_t index = 0; index < capacity; index++) {
    copy->elements[index] = index < length ? iris_dup(buffer->elements[index]) : IRIS_UNIT;
  }
  return copy;
}

static void st_replace(iris_value value, iris_array *buffer) {
  iris_drop(iris_fields(st_array(value))[0]);
  iris_fields(st_array(value))[0] = iris_from_object(&buffer->header);
}

static iris_array *st_writable(iris_value value, uint64_t needed) {
  iris_array *buffer = st_buffer(value);
  if (buffer->header.count == 1 && buffer->length >= needed) return buffer;

  uint64_t capacity = buffer->length;
  if (capacity < needed) {
    capacity = capacity < 4 ? 4 : capacity * 2;
    if (capacity < needed) capacity = needed;
  }
  iris_array *copy = st_copy(value, capacity);
  st_replace(value, copy);
  return copy;
}

static iris_array *st_frozen(iris_value value) {
  iris_array *buffer = st_buffer(value);
  uint64_t length = st_length(value);
  if (buffer->length == length) {
    iris_dup_object(&buffer->header);
    return buffer;
  }

  iris_array *copy = st_copy(value, length);
  st_replace(value, copy);
  iris_dup_object(&copy->header);
  return copy;
}

static iris_value call_just(iris_object *just, iris_value value) {
  iris_dup_object(just);
  return iris_call_1(iris_from_object(just), value);
}

static iris_value nothing_value(iris_object *nothing) {
  iris_dup_object(nothing);
  return iris_from_object(nothing);
}

iris_value Data_Array_ST__new(void) { return st_wrap(iris_array_new(0), 0); }

iris_value Data_Array_ST__unsafeThawImpl(iris_array *array) { return st_wrap(array, array->length); }

iris_array *Data_Array_ST__unsafeFreezeImpl(iris_value array) { return st_frozen(array); }

iris_value Data_Array_ST__thawImpl(iris_array *array) {
  iris_array *copy = iris_array_new(array->length);
  for (uint64_t index = 0; index < array->length; index++) copy->elements[index] = iris_dup(array->elements[index]);
  return st_wrap(copy, array->length);
}

iris_array *Data_Array_ST__freezeImpl(iris_value array) { return st_copy(array, st_length(array)); }

iris_value Data_Array_ST__cloneImpl(iris_value array) {
  uint64_t length = st_length(array);
  return st_wrap(st_copy(array, length), length);
}

int32_t Data_Array_ST__lengthImpl(iris_value array) { return (int32_t)st_length(array); }

iris_value Data_Array_ST__peekImpl(iris_object *just, iris_object *nothing, int32_t index, iris_value array) {
  if (index < 0 || (uint64_t)index >= st_length(array)) return nothing_value(nothing);
  return call_just(just, iris_dup(st_buffer(array)->elements[index]));
}

bool Data_Array_ST__pokeImpl(int32_t index, iris_value value, iris_value array) {
  if (index < 0 || (uint64_t)index >= st_length(array)) return false;
  iris_array *buffer = st_writable(array, st_length(array));
  iris_drop(buffer->elements[index]);
  buffer->elements[index] = iris_dup(value);
  return true;
}

int32_t Data_Array_ST__pushImpl(iris_value value, iris_value array) {
  uint64_t length = st_length(array);
  iris_array *buffer = st_writable(array, length + 1);
  buffer->elements[length] = iris_dup(value);
  st_set_length(array, length + 1);
  return (int32_t)(length + 1);
}

int32_t Data_Array_ST__pushAllImpl(iris_array *values, iris_value array) {
  uint64_t length = st_length(array);
  iris_array *buffer = st_writable(array, length + values->length);
  for (uint64_t index = 0; index < values->length; index++) {
    buffer->elements[length + index] = iris_dup(values->elements[index]);
  }
  st_set_length(array, length + values->length);
  return (int32_t)(length + values->length);
}

iris_value Data_Array_ST__popImpl(iris_object *just, iris_object *nothing, iris_value array) {
  uint64_t length = st_length(array);
  if (length == 0) return nothing_value(nothing);
  iris_array *buffer = st_writable(array, length);
  iris_value value = buffer->elements[length - 1];
  buffer->elements[length - 1] = IRIS_UNIT;
  st_set_length(array, length - 1);
  return call_just(just, value);
}

iris_value Data_Array_ST__shiftImpl(iris_object *just, iris_object *nothing, iris_value array) {
  uint64_t length = st_length(array);
  if (length == 0) return nothing_value(nothing);
  iris_array *buffer = st_writable(array, length);
  iris_value value = buffer->elements[0];
  for (uint64_t index = 1; index < length; index++) buffer->elements[index - 1] = buffer->elements[index];
  buffer->elements[length - 1] = IRIS_UNIT;
  st_set_length(array, length - 1);
  return call_just(just, value);
}

int32_t Data_Array_ST__unshiftAllImpl(iris_array *values, iris_value array) {
  uint64_t length = st_length(array);
  uint64_t count = values->length;
  iris_array *buffer = st_writable(array, length + count);
  for (uint64_t index = length; index > 0; index--) buffer->elements[index - 1 + count] = buffer->elements[index - 1];
  for (uint64_t index = 0; index < count; index++) buffer->elements[index] = iris_dup(values->elements[index]);
  st_set_length(array, length + count);
  return (int32_t)(length + count);
}

static uint64_t splice_start(int32_t start, uint64_t length) {
  if (start < 0) {
    int64_t from_end = (int64_t)length + start;
    return from_end < 0 ? 0 : (uint64_t)from_end;
  }
  return (uint64_t)start > length ? length : (uint64_t)start;
}

iris_array *Data_Array_ST__spliceImpl(int32_t start, int32_t count, iris_array *values, iris_value array) {
  uint64_t length = st_length(array);
  uint64_t from = splice_start(start, length);
  uint64_t removed = count < 0 ? 0 : (uint64_t)count;
  if (removed > length - from) removed = length - from;
  uint64_t inserted = values->length;
  uint64_t total = length - removed + inserted;

  iris_array *buffer = st_writable(array, total > length ? total : length);
  iris_array *result = iris_array_new(removed);
  for (uint64_t index = 0; index < removed; index++) result->elements[index] = buffer->elements[from + index];

  uint64_t tail = length - from - removed;
  if (inserted > removed) {
    for (uint64_t index = tail; index > 0; index--) {
      buffer->elements[from + inserted + index - 1] = buffer->elements[from + removed + index - 1];
    }
  } else {
    for (uint64_t index = 0; index < tail; index++) {
      buffer->elements[from + inserted + index] = buffer->elements[from + removed + index];
    }
    for (uint64_t index = total; index < length; index++) buffer->elements[index] = IRIS_UNIT;
  }
  for (uint64_t index = 0; index < inserted; index++) buffer->elements[from + index] = iris_dup(values->elements[index]);
  st_set_length(array, total);
  return result;
}

typedef struct comparison {
  iris_object *compare;
  iris_object *from_ordering;
} comparison;

static int32_t compare_elements(comparison *state, iris_value left, iris_value right) {
  iris_dup_object(state->compare);
  iris_value ordering = iris_call_2(iris_from_object(state->compare), iris_dup(left), iris_dup(right));
  iris_dup_object(state->from_ordering);
  return iris_to_int(iris_call_1(iris_from_object(state->from_ordering), ordering));
}

static void merge_from_to(comparison *state, iris_value *target, iris_value *source, uint64_t from, uint64_t to) {
  uint64_t middle = from + ((to - from) >> 1);
  if (middle - from > 1) merge_from_to(state, source, target, from, middle);
  if (to - middle > 1) merge_from_to(state, source, target, middle, to);

  uint64_t left = from;
  uint64_t right = middle;
  uint64_t position = from;
  while (left < middle && right < to) {
    if (compare_elements(state, source[left], source[right]) > 0) {
      target[position++] = source[right++];
    } else {
      target[position++] = source[left++];
    }
  }
  while (left < middle) target[position++] = source[left++];
  while (right < to) target[position++] = source[right++];
}

iris_value Data_Array_ST__sortByImpl(iris_object *compare, iris_object *from_ordering, iris_value array) {
  uint64_t length = st_length(array);
  if (length >= 2) {
    iris_array *buffer = st_writable(array, length);
    iris_value *scratch = malloc(sizeof(iris_value) * length);
    if (scratch == NULL) iris_fail("out of memory");
    for (uint64_t index = 0; index < length; index++) scratch[index] = buffer->elements[index];
    comparison state = {compare, from_ordering};
    merge_from_to(&state, buffer->elements, scratch, 0, length);
    free(scratch);
  }
  return iris_dup(array);
}

iris_array *Data_Array_ST__toAssocArrayImpl(iris_value array) {
  static iris_record_layout layout;
  static const char *const names[] = {"value", "index"};
  uint64_t length = st_length(array);
  iris_array *buffer = st_buffer(array);
  iris_array *result = iris_array_new(length);
  for (uint64_t index = 0; index < length; index++) {
    iris_value values[] = {iris_dup(buffer->elements[index]), iris_from_int((int32_t)index)};
    result->elements[index] = iris_from_object(&iris_record_build(&layout, 2, names, values)->header);
  }
  return result;
}
