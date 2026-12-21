#include "iris.h"

iris_value Effect_Ref__newWithSelf(iris_object *initial) {
  iris_reference *reference = iris_alloc(sizeof(iris_reference));
  reference->header.count = 1;
  reference->header.meta = IRIS_META(IRIS_KIND_REFERENCE, 1, 0);
  reference->value = IRIS_UNIT;

  iris_dup_object(initial);
  iris_dup_object(&reference->header);
  reference->value = iris_call_1(iris_from_object(initial), iris_from_object(&reference->header));
  return iris_from_object(&reference->header);
}
