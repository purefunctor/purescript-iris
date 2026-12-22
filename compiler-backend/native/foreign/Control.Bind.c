#include "iris.h"

iris_array *Control_Bind__arrayBind(iris_array *array, iris_object *function) {
  IRIS_BUFFER parts = {0};
  uint64_t total = 0;
  for (uint64_t index = 0; index < array->length; index++) {
    iris_dup_object(function);
    iris_value part = iris_call_1(iris_from_object(function), iris_dup(array->elements[index]));
    iris_buffer_push(&parts, part);
    total += ((iris_array *)iris_as_object(part))->length;
  }

  iris_array *result = iris_array_new(total);
  uint64_t position = 0;
  for (uint64_t index = 0; index < parts.length; index++) {
    iris_array *part = (iris_array *)iris_as_object(parts.elements[index]);
    for (uint64_t element = 0; element < part->length; element++) {
      result->elements[position++] = iris_dup(part->elements[element]);
    }
  }
  return result;
}
