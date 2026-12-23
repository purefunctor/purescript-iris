#include "iris.h"

int32_t Data_Ord__ordArrayImpl(iris_object *compare, iris_array *left, iris_array *right) {
  uint64_t index = 0;
  while (index < left->length && index < right->length) {
    iris_dup_object(compare);
    iris_value first = iris_dup(left->elements[index]);
    iris_value second = iris_dup(right->elements[index]);
    int32_t order = iris_to_int(iris_call_2(iris_from_object(compare), first, second));
    if (order != 0) return order;
    index++;
  }
  if (left->length == right->length) return 0;
  return left->length > right->length ? -1 : 1;
}
