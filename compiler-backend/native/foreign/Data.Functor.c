#include "iris.h"

iris_array *Data_Functor__arrayMap(iris_object *function, iris_array *array) {
  IRIS_ARRAY_BUILDER result = iris_array_builder_new(array->length);
  for (uint64_t index = 0; index < array->length; index++) {
    iris_dup_object(function);
    iris_value element = iris_dup(array->elements[index]);
    iris_array_builder_push(&result, iris_call_1(iris_from_object(function), element));
  }
  return iris_array_builder_finish(&result);
}
