#include "iris.h"

typedef struct traversal {
  iris_object *apply;
  iris_object *map;
  iris_object *pure;
  iris_object *function;
  iris_array *array;
} traversal;

static iris_value array1(iris_closure *self, iris_value first) {
  (void)self;
  iris_array *result = iris_array_new(1);
  result->elements[0] = iris_dup(first);
  return iris_from_object(&result->header);
}

static iris_value array2(iris_closure *self, iris_value first, iris_value second) {
  (void)self;
  iris_array *result = iris_array_new(2);
  result->elements[0] = iris_dup(first);
  result->elements[1] = iris_dup(second);
  return iris_from_object(&result->header);
}

static iris_value array3(iris_closure *self, iris_value first, iris_value second, iris_value third) {
  (void)self;
  iris_array *result = iris_array_new(3);
  result->elements[0] = iris_dup(first);
  result->elements[1] = iris_dup(second);
  result->elements[2] = iris_dup(third);
  return iris_from_object(&result->header);
}

static iris_value concat2(iris_closure *self, iris_value left, iris_value right) {
  (void)self;
  iris_array *first = (iris_array *)iris_as_object(left);
  iris_array *second = (iris_array *)iris_as_object(right);
  iris_array *result = iris_array_new(first->length + second->length);
  for (uint64_t index = 0; index < first->length; index++) {
    result->elements[index] = iris_dup(first->elements[index]);
  }
  for (uint64_t index = 0; index < second->length; index++) {
    result->elements[first->length + index] = iris_dup(second->elements[index]);
  }
  return iris_from_object(&result->header);
}

static iris_value visit(traversal *state, uint64_t index) {
  iris_dup_object(state->function);
  iris_value element = iris_dup(state->array->elements[index]);
  return iris_call_1(iris_from_object(state->function), element);
}

static iris_value map_with(traversal *state, void *code, uint32_t arity, iris_value action) {
  iris_closure *function = iris_closure_new(arity, code, 0);
  iris_dup_object(state->map);
  return iris_call_2(iris_from_object(state->map), iris_from_object(&function->header), action);
}

static iris_value apply_with(traversal *state, iris_value function_action, iris_value action) {
  iris_dup_object(state->apply);
  return iris_call_2(iris_from_object(state->apply), function_action, action);
}

static iris_value go(traversal *state, uint64_t bottom, uint64_t top) {
  switch (top - bottom) {
  case 0: {
    iris_dup_object(state->pure);
    iris_array *empty = iris_array_new(0);
    return iris_call_1(iris_from_object(state->pure), iris_from_object(&empty->header));
  }
  case 1:
    return map_with(state, (void *)array1, 1, visit(state, bottom));
  case 2: {
    IRIS_OWNED partial = map_with(state, (void *)array2, 2, visit(state, bottom));
    iris_value second = visit(state, bottom + 1);
    return apply_with(state, iris_take(&partial), second);
  }
  case 3: {
    IRIS_OWNED partial = map_with(state, (void *)array3, 3, visit(state, bottom));
    iris_value second = visit(state, bottom + 1);
    partial = apply_with(state, iris_take(&partial), second);
    iris_value third = visit(state, bottom + 2);
    return apply_with(state, iris_take(&partial), third);
  }
  default: {
    uint64_t pivot = bottom + (top - bottom) / 4 * 2;
    IRIS_OWNED partial = map_with(state, (void *)concat2, 2, go(state, bottom, pivot));
    iris_value rest = go(state, pivot, top);
    return apply_with(state, iris_take(&partial), rest);
  }
  }
}

iris_value Data_Traversable__traverseArrayImpl(iris_value apply, iris_value map, iris_value pure,
                                               iris_object *function, iris_array *array) {
  traversal state = {iris_as_object(apply), iris_as_object(map), iris_as_object(pure), function, array};
  return go(&state, 0, array->length);
}

iris_value iris_traverse_nonempty(iris_object *apply, iris_object *map, iris_object *function, iris_array *array) {
  traversal state = {apply, map, NULL, function, array};
  return go(&state, 0, array->length);
}
