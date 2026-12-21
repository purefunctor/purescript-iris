#include "iris.h"

static void run_discarding(iris_value action) { iris_drop(iris_call_0(action)); }

static bool run_condition(iris_object *condition) {
  iris_dup_object(condition);
  return iris_to_bool(iris_call_0(iris_from_object(condition)));
}

iris_value Effect__forE(int32_t low, int32_t high, iris_object *function) {
  for (int32_t index = low; index < high; index++) {
    iris_dup_object(function);
    run_discarding(iris_call_1(iris_from_object(function), iris_from_int(index)));
  }
  return IRIS_UNIT;
}

iris_value Effect__foreachE(iris_array *array, iris_object *function) {
  for (uint64_t index = 0; index < array->length; index++) {
    iris_dup_object(function);
    run_discarding(iris_call_1(iris_from_object(function), iris_dup(array->elements[index])));
  }
  return IRIS_UNIT;
}

iris_value Effect__whileE(iris_object *condition, iris_object *body) {
  while (run_condition(condition)) {
    iris_dup_object(body);
    run_discarding(iris_from_object(body));
  }
  return IRIS_UNIT;
}

iris_value Effect__untilE(iris_object *condition) {
  while (!run_condition(condition)) {
  }
  return IRIS_UNIT;
}
