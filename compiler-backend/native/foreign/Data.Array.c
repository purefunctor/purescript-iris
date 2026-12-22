#include "iris.h"

#include <stdlib.h>
#include <string.h>

static iris_array *copy_array(iris_array *array, uint64_t length) {
  iris_array *result = iris_array_new(length);
  for (uint64_t index = 0; index < length && index < array->length; index++) {
    result->elements[index] = iris_dup(array->elements[index]);
  }
  return result;
}

static iris_array *unique_array(iris_array *array) {
  if (array->header.count == 1) {
    iris_count_reuse();
    return array;
  }

  iris_array *copy = copy_array(array, array->length);
  iris_drop_object(&array->header);
  return copy;
}

static iris_object *call_just(iris_object *just, iris_value value) {
  iris_dup_object(just);
  return iris_as_object(iris_call_1(iris_from_object(just), value));
}

static iris_object *nothing_value(iris_object *nothing) {
  iris_dup_object(nothing);
  return nothing;
}

static bool test(iris_object *predicate, iris_value value) {
  iris_dup_object(predicate);
  return iris_to_bool(iris_call_1(iris_from_object(predicate), iris_dup(value)));
}

iris_array *Data_Array__rangeImpl(int32_t start, int32_t end) {
  int64_t step = start > end ? -1 : 1;
  uint64_t length = (uint64_t)(step * ((int64_t)end - (int64_t)start) + 1);
  iris_array *result = iris_array_new(length);
  int64_t value = start;
  for (uint64_t index = 0; index < length; index++) {
    result->elements[index] = iris_from_int((int32_t)value);
    value += step;
  }
  return result;
}

iris_array *Data_Array__replicateImpl(int32_t count, iris_value value) {
  uint64_t length = count < 1 ? 0 : (uint64_t)count;
  iris_array *result = iris_array_new(length);
  for (uint64_t index = 0; index < length; index++) {
    result->elements[index] = iris_dup(value);
  }
  return result;
}

static iris_value cons(iris_closure *self, iris_value head, iris_value tail) {
  (void)self;
  iris_object *cell = iris_alloc(sizeof(iris_object) + 2 * sizeof(iris_value));
  cell->count = 1;
  cell->meta = IRIS_META(IRIS_KIND_DATA, 2, 0);
  iris_fields(cell)[0] = iris_dup(head);
  iris_fields(cell)[1] = iris_dup(tail);
  return iris_from_object(cell);
}

iris_array *Data_Array__fromFoldableImpl(iris_object *foldr, iris_value foldable) {
  iris_closure *function = iris_closure_new(2, (void *)cons, 0);
  iris_dup_object(foldr);
  iris_value list = iris_call_3(iris_from_object(foldr), iris_from_object(&function->header), IRIS_UNIT,
                                iris_dup(foldable));

  uint64_t length = 0;
  for (iris_value cell = list; iris_is_object(cell); cell = iris_fields(iris_as_object(cell))[1]) {
    length++;
  }
  iris_array *result = iris_array_new(length);
  uint64_t index = 0;
  for (iris_value cell = list; iris_is_object(cell); cell = iris_fields(iris_as_object(cell))[1]) {
    result->elements[index++] = iris_dup(iris_fields(iris_as_object(cell))[0]);
  }
  iris_drop(list);
  return result;
}

int32_t Data_Array__length(iris_array *array) { return (int32_t)array->length; }

iris_value Data_Array__unconsImpl(iris_object *empty, iris_object *next, iris_array *array) {
  if (array->length == 0) {
    iris_dup_object(empty);
    return iris_call_1(iris_from_object(empty), IRIS_UNIT);
  }

  iris_array *rest = iris_array_new(array->length - 1);
  for (uint64_t index = 1; index < array->length; index++) {
    rest->elements[index - 1] = iris_dup(array->elements[index]);
  }
  iris_dup_object(next);
  return iris_call_2(iris_from_object(next), iris_dup(array->elements[0]), iris_from_object(&rest->header));
}

iris_object *Data_Array__indexImpl(iris_object *just, iris_object *nothing, iris_array *array, int32_t index) {
  if (index < 0 || (uint64_t)index >= array->length) return nothing_value(nothing);
  return call_just(just, iris_dup(array->elements[index]));
}

iris_object *Data_Array__findMapImpl(iris_object *nothing, iris_object *is_just, iris_object *function,
                                     iris_array *array) {
  for (uint64_t index = 0; index < array->length; index++) {
    iris_dup_object(function);
    iris_value result = iris_call_1(iris_from_object(function), iris_dup(array->elements[index]));
    iris_dup_object(is_just);
    iris_dup(result);
    if (iris_to_bool(iris_call_1(iris_from_object(is_just), result))) return iris_as_object(result);
    iris_drop(result);
  }
  return nothing_value(nothing);
}

iris_object *Data_Array__findIndexImpl(iris_object *just, iris_object *nothing, iris_object *predicate,
                                       iris_array *array) {
  for (uint64_t index = 0; index < array->length; index++) {
    if (test(predicate, array->elements[index])) return call_just(just, iris_from_int((int32_t)index));
  }
  return nothing_value(nothing);
}

iris_object *Data_Array__findLastIndexImpl(iris_object *just, iris_object *nothing, iris_object *predicate,
                                           iris_array *array) {
  for (uint64_t index = array->length; index > 0; index--) {
    if (test(predicate, array->elements[index - 1])) return call_just(just, iris_from_int((int32_t)(index - 1)));
  }
  return nothing_value(nothing);
}

iris_object *Data_Array___insertAt(iris_object *just, iris_object *nothing, int32_t position, iris_value value,
                                   iris_array *array) {
  if (position < 0 || (uint64_t)position > array->length) return nothing_value(nothing);
  iris_array *result = iris_array_new(array->length + 1);
  for (uint64_t index = 0; index < (uint64_t)position; index++) {
    result->elements[index] = iris_dup(array->elements[index]);
  }
  result->elements[position] = iris_dup(value);
  for (uint64_t index = (uint64_t)position; index < array->length; index++) {
    result->elements[index + 1] = iris_dup(array->elements[index]);
  }
  return call_just(just, iris_from_object(&result->header));
}

iris_object *Data_Array___deleteAt(iris_object *just, iris_object *nothing, int32_t position, iris_array *array) {
  if (position < 0 || (uint64_t)position >= array->length) return nothing_value(nothing);
  iris_array *result = iris_array_new(array->length - 1);
  uint64_t target = 0;
  for (uint64_t index = 0; index < array->length; index++) {
    if (index != (uint64_t)position) result->elements[target++] = iris_dup(array->elements[index]);
  }
  return call_just(just, iris_from_object(&result->header));
}

iris_object *Data_Array___updateAt(iris_object *just, iris_object *nothing, int32_t position, iris_value value,
                                   iris_array *array) {
  if (position < 0 || (uint64_t)position >= array->length) {
    iris_drop_object(&array->header);
    return nothing_value(nothing);
  }

  iris_array *result = unique_array(array);
  iris_drop(result->elements[position]);
  result->elements[position] = iris_dup(value);
  return call_just(just, iris_from_object(&result->header));
}

iris_array *Data_Array__reverse(iris_array *array) {
  iris_array *result = unique_array(array);
  for (uint64_t low = 0, high = result->length; low + 1 < high; low++, high--) {
    iris_value element = result->elements[low];
    result->elements[low] = result->elements[high - 1];
    result->elements[high - 1] = element;
  }
  return result;
}

iris_array *Data_Array__concat(iris_array *arrays) {
  uint64_t length = 0;
  for (uint64_t index = 0; index < arrays->length; index++) {
    length += ((iris_array *)iris_as_object(arrays->elements[index]))->length;
  }
  iris_array *result = iris_array_new(length);
  uint64_t position = 0;
  for (uint64_t index = 0; index < arrays->length; index++) {
    iris_array *part = (iris_array *)iris_as_object(arrays->elements[index]);
    for (uint64_t element = 0; element < part->length; element++) {
      result->elements[position++] = iris_dup(part->elements[element]);
    }
  }
  return result;
}

static iris_array *select_elements(iris_array *array, const bool *selected, uint64_t count) {
  iris_array *result = iris_array_new(count);
  uint64_t position = 0;
  for (uint64_t index = 0; index < array->length; index++) {
    if (selected[index]) result->elements[position++] = iris_dup(array->elements[index]);
  }
  return result;
}

iris_array *Data_Array__filterImpl(iris_object *predicate, iris_array *array) {
  IRIS_MEMORY bool *selected = malloc(array->length + 1);
  if (selected == NULL) iris_fail("out of memory");
  uint64_t count = 0;
  for (uint64_t index = 0; index < array->length; index++) {
    selected[index] = test(predicate, array->elements[index]);
    count += selected[index];
  }
  return select_elements(array, selected, count);
}

iris_record *Data_Array__partitionImpl(iris_object *predicate, iris_array *array) {
  IRIS_MEMORY bool *selected = malloc(array->length + 1);
  IRIS_MEMORY bool *rejected = malloc(array->length + 1);
  if (selected == NULL || rejected == NULL) iris_fail("out of memory");
  uint64_t count = 0;
  for (uint64_t index = 0; index < array->length; index++) {
    selected[index] = test(predicate, array->elements[index]);
    rejected[index] = !selected[index];
    count += selected[index];
  }
  iris_array *yes = select_elements(array, selected, count);
  iris_array *no = select_elements(array, rejected, array->length - count);

  static iris_record_layout layout;
  static const char *const names[] = {"yes", "no"};
  iris_value values[] = {iris_from_object(&yes->header), iris_from_object(&no->header)};
  return iris_record_build(&layout, 2, names, values);
}

iris_array *Data_Array__scanlImpl(iris_object *function, iris_value initial, iris_array *array) {
  IRIS_ARRAY_BUILDER result = iris_array_builder_new(array->length);
  iris_value accumulator = iris_dup(initial);
  for (uint64_t index = 0; index < array->length; index++) {
    iris_dup_object(function);
    accumulator = iris_call_2(iris_from_object(function), accumulator, iris_dup(array->elements[index]));
    iris_array_builder_push(&result, iris_dup(accumulator));
  }
  iris_drop(accumulator);
  return iris_array_builder_finish(&result);
}

iris_array *Data_Array__scanrImpl(iris_object *function, iris_value initial, iris_array *array) {
  iris_array *result = iris_array_new(array->length);
  IRIS_OWNED owned = iris_from_object(&result->header);
  for (uint64_t index = 0; index < result->length; index++) result->elements[index] = IRIS_UNIT;

  iris_value accumulator = iris_dup(initial);
  for (uint64_t index = array->length; index > 0; index--) {
    iris_dup_object(function);
    accumulator = iris_call_2(iris_from_object(function), iris_dup(array->elements[index - 1]), accumulator);
    result->elements[index - 1] = iris_dup(accumulator);
  }
  iris_drop(accumulator);
  iris_take(&owned);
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

iris_array *Data_Array__sortByImpl(iris_object *compare, iris_object *from_ordering, iris_array *array) {
  if (array->length < 2) {
    iris_dup_object(&array->header);
    return array;
  }

  size_t bytes = sizeof(iris_value) * array->length;
  IRIS_MEMORY iris_value *sorted = malloc(bytes);
  IRIS_MEMORY iris_value *scratch = malloc(bytes);
  if (sorted == NULL || scratch == NULL) iris_fail("out of memory");
  memcpy(sorted, array->elements, bytes);
  memcpy(scratch, array->elements, bytes);
  comparison state = {compare, from_ordering};
  merge_from_to(&state, sorted, scratch, 0, array->length);

  iris_array *result = iris_array_new(array->length);
  for (uint64_t index = 0; index < result->length; index++) result->elements[index] = iris_dup(sorted[index]);
  return result;
}

static uint64_t slice_bound(int32_t bound, uint64_t length) {
  if (bound < 0) {
    int64_t from_end = (int64_t)length + bound;
    return from_end < 0 ? 0 : (uint64_t)from_end;
  }
  return (uint64_t)bound > length ? length : (uint64_t)bound;
}

iris_array *Data_Array__sliceImpl(int32_t start, int32_t end, iris_array *array) {
  uint64_t from = slice_bound(start, array->length);
  uint64_t to = slice_bound(end, array->length);
  uint64_t length = to > from ? to - from : 0;
  iris_array *result = iris_array_new(length);
  for (uint64_t index = 0; index < length; index++) {
    result->elements[index] = iris_dup(array->elements[from + index]);
  }
  return result;
}

iris_array *Data_Array__zipWithImpl(iris_object *function, iris_array *left, iris_array *right) {
  uint64_t length = left->length < right->length ? left->length : right->length;
  IRIS_ARRAY_BUILDER result = iris_array_builder_new(length);
  for (uint64_t index = 0; index < length; index++) {
    iris_dup_object(function);
    iris_value value = iris_call_2(iris_from_object(function), iris_dup(left->elements[index]),
                                   iris_dup(right->elements[index]));
    iris_array_builder_push(&result, value);
  }
  return iris_array_builder_finish(&result);
}

bool Data_Array__anyImpl(iris_object *predicate, iris_array *array) {
  for (uint64_t index = 0; index < array->length; index++) {
    if (test(predicate, array->elements[index])) return true;
  }
  return false;
}

bool Data_Array__allImpl(iris_object *predicate, iris_array *array) {
  for (uint64_t index = 0; index < array->length; index++) {
    if (!test(predicate, array->elements[index])) return false;
  }
  return true;
}

iris_value Data_Array__unsafeIndexImpl(iris_array *array, int32_t index) {
  if (index < 0 || (uint64_t)index >= array->length) iris_fail("Data.Array.unsafeIndex: index out of bounds");
  return iris_dup(array->elements[index]);
}
