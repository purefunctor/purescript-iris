#include "iris.h"

iris_array *Data_Semigroup__concatArray(iris_array *left, iris_array *right) {
  if (left->length == 0) {
    iris_dup_object(&right->header);
    return right;
  }
  if (right->length == 0) {
    iris_dup_object(&left->header);
    return left;
  }

  iris_array *result = iris_array_new(left->length + right->length);
  for (uint64_t index = 0; index < left->length; index++) {
    result->elements[index] = iris_dup(left->elements[index]);
  }
  for (uint64_t index = 0; index < right->length; index++) {
    result->elements[left->length + index] = iris_dup(right->elements[index]);
  }
  return result;
}
