#include "iris.h"

#include <stdlib.h>

iris_record *Record_Unsafe_Union__unsafeUnionFn(iris_record *left, iris_record *right) {
  const iris_shape *left_shape = left->shape;
  const iris_shape *right_shape = right->shape;
  uint32_t *labels = malloc(sizeof(uint32_t) * (left_shape->count + right_shape->count + 1));
  if (labels == NULL) iris_fail("out of memory");

  uint32_t total = 0;
  uint32_t left_index = 0;
  uint32_t right_index = 0;
  while (left_index < left_shape->count || right_index < right_shape->count) {
    if (right_index == right_shape->count ||
        (left_index < left_shape->count && left_shape->labels[left_index] <= right_shape->labels[right_index])) {
      if (right_index < right_shape->count && left_shape->labels[left_index] == right_shape->labels[right_index]) {
        right_index++;
      }
      labels[total++] = left_shape->labels[left_index++];
    } else {
      labels[total++] = right_shape->labels[right_index++];
    }
  }

  iris_record *result = iris_record_new(iris_shape_intern(total, labels));
  free(labels);
  for (uint32_t index = 0; index < total; index++) {
    uint32_t label = result->shape->labels[index];
    uint32_t slot = iris_record_slot(left, label);
    iris_value value = slot != UINT32_MAX ? left->values[slot] : right->values[iris_record_slot(right, label)];
    result->values[index] = iris_dup(value);
  }
  return result;
}
