#include "iris.h"

static const iris_shape evidence_shape = {.count = 0};

static iris_record evidence = {
    .header = {.count = 0, .meta = IRIS_META(IRIS_KIND_RECORD, 0, 0)},
    .shape = &evidence_shape,
};

iris_value Partial_Unsafe___unsafePartial(iris_value function) {
  return iris_call_1(iris_dup(function), iris_from_object(&evidence.header));
}
