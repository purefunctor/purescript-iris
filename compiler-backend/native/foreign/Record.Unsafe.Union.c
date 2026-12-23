#include "iris.h"

iris_record *Record_Unsafe_Union__unsafeUnionFn(iris_record *left, iris_record *right) {
  const iris_shape *left_shape = left->shape;
  const iris_shape *shape = right->shape;
  for (uint32_t index = 0; index < left_shape->count; index++) {
    shape = iris_shape_insert(shape, left_shape->labels[iris_shape_slot(left_shape, index)]);
  }

  iris_record *result = iris_record_new(shape);
  for (uint32_t index = 0; index < shape->count; index++) {
    uint32_t label = shape->labels[index];
    uint32_t slot = iris_record_slot(left, label);
    iris_value value = slot != UINT32_MAX ? left->values[slot] : right->values[iris_record_slot(right, label)];
    result->values[index] = iris_dup(value);
  }
  return result;
}
