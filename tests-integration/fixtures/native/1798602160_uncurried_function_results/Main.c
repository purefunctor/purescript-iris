#include "iris.h"

static iris_value scale(iris_closure *self, iris_value value) {
  return iris_from_int(iris_to_int(iris_closure_capture(self, 0)) * iris_to_int(value));
}

static iris_value offset(iris_closure *self, iris_value value) {
  return iris_from_int(iris_to_int(iris_closure_capture(self, 0)) + iris_to_int(value));
}

iris_object *Main__makeScaler(int32_t factor) {
  iris_closure *function = iris_closure_new(1, (void *)scale, 1);
  iris_closure_set_capture(function, 0, iris_from_int(factor));
  return &function->header;
}

iris_object *Main__makeOffset(int32_t left, int32_t right) {
  iris_closure *function = iris_closure_new(1, (void *)offset, 1);
  iris_closure_set_capture(function, 0, iris_from_int(left + right));
  return &function->header;
}
