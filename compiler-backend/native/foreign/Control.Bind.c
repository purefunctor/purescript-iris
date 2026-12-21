#include "iris.h"

#include <stdlib.h>

iris_array *Control_Bind__arrayBind(iris_array *array, iris_object *function) {
  iris_array **parts = malloc(sizeof(iris_array *) * (array->length + 1));
  if (parts == NULL) iris_fail("out of memory");
  uint64_t total = 0;
  for (uint64_t index = 0; index < array->length; index++) {
    iris_dup_object(function);
    iris_value element = iris_dup(array->elements[index]);
    iris_value part = iris_call_1(iris_from_object(function), element);
    parts[index] = (iris_array *)iris_as_object(part);
    total += parts[index]->length;
  }

  iris_array *result = iris_array_new(total);
  uint64_t position = 0;
  for (uint64_t index = 0; index < array->length; index++) {
    iris_array *part = parts[index];
    for (uint64_t element = 0; element < part->length; element++) {
      result->elements[position++] = iris_dup(part->elements[element]);
    }
    iris_drop_object(&part->header);
  }
  free(parts);
  return result;
}
