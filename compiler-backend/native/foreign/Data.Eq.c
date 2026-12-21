#include "iris.h"

bool Data_Eq__eqArrayImpl(iris_object *equal, iris_array *left, iris_array *right) {
  if (left->length != right->length) return false;
  for (uint64_t index = 0; index < left->length; index++) {
    iris_dup_object(equal);
    iris_value first = iris_dup(left->elements[index]);
    iris_value second = iris_dup(right->elements[index]);
    if (!iris_to_bool(iris_call_2(iris_from_object(equal), first, second))) return false;
  }
  return true;
}
