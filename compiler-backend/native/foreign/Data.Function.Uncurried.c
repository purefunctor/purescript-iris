#include "iris.h"

iris_value Data_Function_Uncurried__mkFn0(iris_object *function) {
  iris_dup_object(function);
  return iris_call_1(iris_from_object(function), IRIS_UNIT);
}
