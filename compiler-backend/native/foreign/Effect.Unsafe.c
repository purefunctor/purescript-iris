#include "iris.h"

iris_value Effect_Unsafe__unsafePerformEffect(iris_object *effect) {
  iris_dup_object(effect);
  return iris_call_0(iris_from_object(effect));
}
