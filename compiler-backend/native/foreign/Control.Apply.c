#include "iris.h"

iris_array *Control_Apply__arrayApply(iris_array *functions, iris_array *values) {
  IRIS_ARRAY_BUILDER result = iris_array_builder_new(functions->length * values->length);
  for (uint64_t outer = 0; outer < functions->length; outer++) {
    iris_value function = functions->elements[outer];
    for (uint64_t inner = 0; inner < values->length; inner++) {
      iris_value value = iris_dup(values->elements[inner]);
      iris_array_builder_push(&result, iris_call_1(iris_dup(function), value));
    }
  }
  return iris_array_builder_finish(&result);
}
