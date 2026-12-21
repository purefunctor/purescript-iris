#include "iris.h"

static iris_array *st_buffer(iris_value value) {
  return (iris_array *)iris_as_object(iris_fields(iris_as_object(value))[0]);
}

static uint64_t st_length(iris_value value) { return (uint64_t)iris_to_int(iris_fields(iris_as_object(value))[1]); }

iris_value Data_Array_ST_Partial__peekImpl(int32_t index, iris_value array) {
  if (index < 0 || (uint64_t)index >= st_length(array)) iris_fail("Data.Array.ST.Partial.peek: index out of bounds");
  return iris_dup(st_buffer(array)->elements[index]);
}

iris_value Data_Array_ST_Partial__pokeImpl(int32_t index, iris_value value, iris_value array) {
  if (index < 0 || (uint64_t)index >= st_length(array)) iris_fail("Data.Array.ST.Partial.poke: index out of bounds");
  iris_array *buffer = st_buffer(array);
  if (buffer->header.count != 1) {
    iris_array *copy = iris_array_new(buffer->length);
    for (uint64_t position = 0; position < buffer->length; position++) {
      copy->elements[position] = iris_dup(buffer->elements[position]);
    }
    iris_drop_object(&buffer->header);
    iris_fields(iris_as_object(array))[0] = iris_from_object(&copy->header);
    buffer = copy;
  }
  iris_drop(buffer->elements[index]);
  buffer->elements[index] = iris_dup(value);
  return IRIS_UNIT;
}
