#include "iris.h"

#include <stdlib.h>

static iris_value call(iris_value function, iris_value argument) { return iris_call_1(iris_dup(function), argument); }

iris_array *Data_Unfoldable1__unfoldr1ArrayImpl(iris_value is_nothing, iris_value from_just, iris_value first,
                                                iris_value second, iris_object *function, iris_value seed) {
  iris_value *elements = NULL;
  uint64_t length = 0;
  uint64_t capacity = 0;
  iris_value value = iris_dup(seed);
  for (;;) {
    iris_dup_object(function);
    iris_value tuple = iris_call_1(iris_from_object(function), value);
    if (length == capacity) {
      capacity = capacity == 0 ? 8 : capacity * 2;
      elements = realloc(elements, sizeof(iris_value) * capacity);
      if (elements == NULL) iris_fail("out of memory");
    }
    elements[length++] = call(first, iris_dup(tuple));
    iris_value maybe = call(second, tuple);
    if (iris_to_bool(call(is_nothing, iris_dup(maybe)))) {
      iris_drop(maybe);
      break;
    }
    value = call(from_just, maybe);
  }
  iris_array *result = iris_array_new(length);
  for (uint64_t index = 0; index < length; index++) result->elements[index] = elements[index];
  free(elements);
  return result;
}
