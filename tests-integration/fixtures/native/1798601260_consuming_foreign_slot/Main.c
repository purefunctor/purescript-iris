#include "iris.h"

#include <string.h>

iris_value Main__emptyBuffer(void) { return iris_from_object(&iris_array_new(0)->header); }

iris_value Main__push(int32_t value, iris_value input) {
  iris_array *buffer = (iris_array *)iris_as_object(input);
  uint64_t length = buffer->length;
  iris_array *result = iris_array_new(length + 1);
  if (buffer->header.count == 1) {
    memcpy(result->elements, buffer->elements, length * sizeof(iris_value));
    iris_free(&buffer->header);
    iris_count_reuse();
  } else {
    for (uint64_t index = 0; index < length; index++) {
      result->elements[index] = iris_dup(buffer->elements[index]);
    }
    iris_drop_object(&buffer->header);
  }
  result->elements[length] = iris_from_int(value);
  return iris_from_object(&result->header);
}

iris_value Main__pushLabelled(iris_string *label, iris_value buffer) {
  return Main__push((int32_t)label->length, buffer);
}

int32_t Main__total(iris_value input) {
  iris_array *buffer = (iris_array *)iris_as_object(input);
  int32_t sum = 0;
  for (uint64_t index = 0; index < buffer->length; index++) {
    sum += iris_to_int(buffer->elements[index]);
  }
  return sum;
}
