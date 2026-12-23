#include "iris.h"

iris_array *Control_Extend__arrayExtend(iris_object *function, iris_array *array) {
  IRIS_ARRAY_BUILDER result = iris_array_builder_new(array->length);
  for (uint64_t start = 0; start < array->length; start++) {
    iris_array *suffix = iris_array_new(array->length - start);
    for (uint64_t index = start; index < array->length; index++) {
      suffix->elements[index - start] = iris_dup(array->elements[index]);
    }
    iris_dup_object(function);
    iris_array_builder_push(&result, iris_call_1(iris_from_object(function), iris_from_object(&suffix->header)));
  }
  return iris_array_builder_finish(&result);
}
