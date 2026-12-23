#include "iris.h"

int32_t Test_QuickCheck_Gen__float32ToInt32(double value) {
  if (value != value) return 0x7FC00000;
  float single = (float)value;
  int32_t bits;
  __builtin_memcpy(&bits, &single, sizeof bits);
  return bits;
}
