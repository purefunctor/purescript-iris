#include "iris.h"

#include <stdlib.h>

typedef struct buffer {
  iris_value *elements;
  uint64_t length;
  uint64_t capacity;
} buffer;

static void push(buffer *buffer, iris_value value) {
  if (buffer->length == buffer->capacity) {
    buffer->capacity = buffer->capacity == 0 ? 8 : buffer->capacity * 2;
    buffer->elements = realloc(buffer->elements, sizeof(iris_value) * buffer->capacity);
    if (buffer->elements == NULL) iris_fail("out of memory");
  }
  buffer->elements[buffer->length++] = value;
}

static iris_array *finish(buffer *buffer) {
  iris_array *result = iris_array_new(buffer->length);
  for (uint64_t index = 0; index < buffer->length; index++) result->elements[index] = buffer->elements[index];
  free(buffer->elements);
  return result;
}

static iris_value call(iris_value function, iris_value argument) { return iris_call_1(iris_dup(function), argument); }

iris_array *Data_Unfoldable__unfoldrArrayImpl(iris_value is_nothing, iris_value from_just, iris_value first,
                                              iris_value second, iris_object *function, iris_value seed) {
  buffer result = {0};
  iris_value value = iris_dup(seed);
  for (;;) {
    iris_dup_object(function);
    iris_value maybe = iris_call_1(iris_from_object(function), value);
    if (iris_to_bool(call(is_nothing, iris_dup(maybe)))) {
      iris_drop(maybe);
      return finish(&result);
    }
    iris_value tuple = call(from_just, maybe);
    push(&result, call(first, iris_dup(tuple)));
    value = call(second, tuple);
  }
}
