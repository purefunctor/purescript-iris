#include "iris.h"

static iris_value call(iris_value function, iris_value argument) { return iris_call_1(iris_dup(function), argument); }

iris_array *Data_Unfoldable__unfoldrArrayImpl(iris_value is_nothing, iris_value from_just, iris_value first,
                                              iris_value second, iris_object *function, iris_value seed) {
  IRIS_BUFFER result = {0};
  iris_value value = iris_dup(seed);
  for (;;) {
    iris_dup_object(function);
    iris_value maybe = iris_call_1(iris_from_object(function), value);
    if (iris_to_bool(call(is_nothing, iris_dup(maybe)))) {
      iris_drop(maybe);
      return iris_buffer_finish(&result);
    }
    iris_value tuple = call(from_just, maybe);
    iris_buffer_push(&result, call(first, iris_dup(tuple)));
    value = call(second, tuple);
  }
}
