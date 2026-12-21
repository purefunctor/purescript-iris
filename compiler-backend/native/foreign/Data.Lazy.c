#include "iris.h"

iris_value Data_Lazy__defer(iris_object *thunk) {
  iris_object *lazy = iris_alloc(sizeof(iris_object) + 2 * sizeof(iris_value));
  lazy->count = 1;
  lazy->meta = IRIS_META(IRIS_KIND_DATA, 2, 0);
  iris_dup_object(thunk);
  iris_fields(lazy)[0] = iris_from_object(thunk);
  iris_fields(lazy)[1] = IRIS_UNIT;
  return iris_from_object(lazy);
}

iris_value Data_Lazy__force(iris_value value) {
  iris_object *lazy = iris_as_object(value);
  iris_value thunk = iris_fields(lazy)[0];
  if (iris_is_object(thunk)) {
    iris_value result = iris_call_1(iris_dup(thunk), IRIS_UNIT);
    if (lazy->count == 0) iris_make_immortal(result);
    iris_fields(lazy)[0] = IRIS_UNIT;
    iris_drop(iris_fields(lazy)[1]);
    iris_fields(lazy)[1] = result;
    iris_drop(thunk);
  }
  return iris_dup(iris_fields(lazy)[1]);
}
