#include "iris.h"

iris_value Test_Assert__assertImpl(iris_string *message, bool success) {
  if (success) return IRIS_UNIT;
  iris_string *name = iris_string_from_ascii("Error");
  iris_value error = iris_error_new(message, name);
  iris_drop_object(&name->header);
  iris_throw(error);
}

static iris_value run_function(void *function) {
  iris_dup_object(function);
  return iris_call_1(iris_from_object(function), IRIS_UNIT);
}

bool Test_Assert__checkThrows(iris_object *function) {
  iris_value result;
  bool returned = iris_try(run_function, function, &result);
  iris_drop(result);
  return !returned;
}
