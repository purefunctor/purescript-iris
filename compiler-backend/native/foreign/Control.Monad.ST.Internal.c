#include "iris.h"

static void run_discarding(iris_value action) { iris_drop(iris_call_0(action)); }

static bool run_condition(iris_object *condition) {
  iris_dup_object(condition);
  return iris_to_bool(iris_call_0(iris_from_object(condition)));
}

iris_value Control_Monad_ST_Internal__for(int32_t low, int32_t high, iris_object *function) {
  for (int32_t index = low; index < high; index++) {
    iris_dup_object(function);
    run_discarding(iris_call_1(iris_from_object(function), iris_from_int(index)));
  }
  return IRIS_UNIT;
}

iris_value Control_Monad_ST_Internal__foreach(iris_array *array, iris_object *function) {
  for (uint64_t index = 0; index < array->length; index++) {
    iris_dup_object(function);
    run_discarding(iris_call_1(iris_from_object(function), iris_dup(array->elements[index])));
  }
  return IRIS_UNIT;
}

iris_value Control_Monad_ST_Internal__while(iris_object *condition, iris_object *body) {
  while (run_condition(condition)) {
    iris_dup_object(body);
    run_discarding(iris_from_object(body));
  }
  return IRIS_UNIT;
}

iris_value Control_Monad_ST_Internal__new(iris_value value) {
  iris_reference *reference = iris_alloc(sizeof(iris_reference));
  reference->header.count = 1;
  reference->header.meta = IRIS_META(IRIS_KIND_REFERENCE, 1, 0);
  reference->value = iris_dup(value);
  return iris_from_object(&reference->header);
}

iris_value Control_Monad_ST_Internal__read(iris_value reference) {
  return iris_dup(((iris_reference *)iris_as_object(reference))->value);
}

iris_value Control_Monad_ST_Internal__write(iris_value value, iris_value reference) {
  iris_reference *target = (iris_reference *)iris_as_object(reference);
  iris_value previous = target->value;
  target->value = iris_dup(value);
  iris_drop(previous);
  return iris_dup(value);
}

iris_value Control_Monad_ST_Internal__modifyImpl(iris_object *function, iris_value reference) {
  static uint32_t state_label = UINT32_MAX;
  static uint32_t value_label = UINT32_MAX;
  if (state_label == UINT32_MAX) {
    state_label = iris_label("state");
    value_label = iris_label("value");
  }

  iris_reference *target = (iris_reference *)iris_as_object(reference);
  iris_dup_object(function);
  iris_value result = iris_call_1(iris_from_object(function), iris_dup(target->value));
  iris_record *record = (iris_record *)iris_as_object(result);
  iris_value state = iris_dup(iris_record_get(record, state_label));
  iris_value value = iris_dup(iris_record_get(record, value_label));
  iris_drop(result);

  iris_value previous = target->value;
  target->value = state;
  iris_drop(previous);
  return value;
}
