#include "iris.h"

iris_value iris_traverse_nonempty(iris_object *apply, iris_object *map, iris_object *function, iris_array *array);

iris_value Data_Array_NonEmpty_Internal__foldr1Impl(iris_object *function, iris_array *array) {
  iris_value accumulator = iris_dup(array->elements[array->length - 1]);
  for (uint64_t index = array->length - 1; index > 0; index--) {
    iris_dup_object(function);
    iris_value element = iris_dup(array->elements[index - 1]);
    accumulator = iris_call_2(iris_from_object(function), element, accumulator);
  }
  return accumulator;
}

iris_value Data_Array_NonEmpty_Internal__foldl1Impl(iris_object *function, iris_array *array) {
  iris_value accumulator = iris_dup(array->elements[0]);
  for (uint64_t index = 1; index < array->length; index++) {
    iris_dup_object(function);
    iris_value element = iris_dup(array->elements[index]);
    accumulator = iris_call_2(iris_from_object(function), accumulator, element);
  }
  return accumulator;
}

static iris_value traverse1(iris_closure *self, iris_value array) {
  iris_object *apply = iris_as_object(iris_closure_capture(self, 0));
  iris_object *map = iris_as_object(iris_closure_capture(self, 1));
  iris_object *function = iris_as_object(iris_closure_capture(self, 2));
  return iris_traverse_nonempty(apply, map, function, (iris_array *)iris_as_object(array));
}

iris_closure *Data_Array_NonEmpty_Internal__traverse1Impl(iris_object *apply, iris_object *map,
                                                          iris_object *function) {
  iris_closure *traversal = iris_closure_new(1, (void *)traverse1, 3);
  iris_dup_object(apply);
  iris_dup_object(map);
  iris_dup_object(function);
  iris_closure_set_capture(traversal, 0, iris_from_object(apply));
  iris_closure_set_capture(traversal, 1, iris_from_object(map));
  iris_closure_set_capture(traversal, 2, iris_from_object(function));
  return traversal;
}
