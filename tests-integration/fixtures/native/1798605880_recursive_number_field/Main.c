#include "iris.h"

#include <string.h>

double Main__makeNaN(int32_t payload) {
  uint64_t bits = UINT64_C(0x7ff8000000000000) | (uint32_t)payload;
  double value;
  memcpy(&value, &bits, sizeof(value));
  return value;
}

int32_t Main__payload(double value) {
  uint64_t bits;
  memcpy(&bits, &value, sizeof(bits));
  return (int32_t)bits;
}
