#include "iris.h"

iris_array *Control_Apply__arrayApply(iris_array *functions, iris_array *values) {
  iris_array *result = iris_array_new(functions->length * values->length);
  uint64_t position = 0;
  for (uint64_t outer = 0; outer < functions->length; outer++) {
    iris_value function = functions->elements[outer];
    for (uint64_t inner = 0; inner < values->length; inner++) {
      iris_value value = iris_dup(values->elements[inner]);
      result->elements[position++] = iris_call_1(iris_dup(function), value);
    }
  }
  return result;
}
