#include "iris.h"

iris_value Effect_Ref__newWithSelf(iris_object *initial) {
  iris_reference *reference = iris_alloc(sizeof(iris_reference));
  reference->header.count = 1;
  reference->header.meta = IRIS_META(IRIS_KIND_REFERENCE, 1, 0);
  reference->value = IRIS_UNIT;

  IRIS_OWNED owned = iris_from_object(&reference->header);
  iris_dup_object(initial);
  iris_value value = iris_call_1(iris_from_object(initial), iris_dup(owned));
  iris_value previous = reference->value;
  reference->value = value;
  iris_drop(previous);
  return iris_take(&owned);
}

iris_value Effect_Ref___new(iris_value value) {
  iris_reference *reference = iris_alloc(sizeof(iris_reference));
  reference->header.count = 1;
  reference->header.meta = IRIS_META(IRIS_KIND_REFERENCE, 1, 0);
  reference->value = iris_dup(value);
  return iris_from_object(&reference->header);
}

iris_value Effect_Ref__read(iris_value reference) {
  return iris_dup(((iris_reference *)iris_as_object(reference))->value);
}

iris_value Effect_Ref__write(iris_value value, iris_value reference) {
  iris_reference *target = (iris_reference *)iris_as_object(reference);
  iris_value previous = target->value;
  target->value = iris_dup(value);
  iris_drop(previous);
  return IRIS_UNIT;
}

iris_value Effect_Ref__modifyImpl(iris_object *function, iris_value reference) {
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
