#include "iris.h"

int32_t Data_EuclideanRing__intDegree(int32_t value) {
  int64_t magnitude = value < 0 ? -(int64_t)value : (int64_t)value;
  return magnitude > INT32_MAX ? INT32_MAX : (int32_t)magnitude;
}
