#include "iris.h"

iris_array *Data_FunctorWithIndex__mapWithIndexArray(iris_object *function, iris_array *array) {
  IRIS_ARRAY_BUILDER result = iris_array_builder_new(array->length);
  for (uint64_t index = 0; index < array->length; index++) {
    iris_dup_object(function);
    iris_value element = iris_dup(array->elements[index]);
    iris_array_builder_push(&result, iris_call_2(iris_from_object(function), iris_from_int((int32_t)index), element));
  }
  return iris_array_builder_finish(&result);
}
