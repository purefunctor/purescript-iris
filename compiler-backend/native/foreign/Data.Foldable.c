#include "iris.h"

iris_value Data_Foldable__foldrArray(iris_object *function, iris_value initial, iris_array *array) {
  iris_value accumulator = iris_dup(initial);
  for (uint64_t index = array->length; index > 0; index--) {
    iris_dup_object(function);
    iris_value element = iris_dup(array->elements[index - 1]);
    accumulator = iris_call_2(iris_from_object(function), element, accumulator);
  }
  return accumulator;
}

iris_value Data_Foldable__foldlArray(iris_object *function, iris_value initial, iris_array *array) {
  iris_value accumulator = iris_dup(initial);
  for (uint64_t index = 0; index < array->length; index++) {
    iris_dup_object(function);
    iris_value element = iris_dup(array->elements[index]);
    accumulator = iris_call_2(iris_from_object(function), accumulator, element);
  }
  return accumulator;
}
