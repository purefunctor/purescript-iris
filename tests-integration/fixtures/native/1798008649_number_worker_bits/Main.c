#include "iris.h"
#include <string.h>

double Main__sample(int32_t index) {
  const uint64_t samples[] = {0x7ff8000000000042ull, 0xfff8000000000001ull, 0x8000000000000000ull, 0};
  double value;
  memcpy(&value, &samples[index], sizeof(value));
  return value;
}

iris_string *Main__inspect(double value) {
  uint64_t bits;
  memcpy(&bits, &value, sizeof(bits));
  if (bits == 0x7ff8000000000000ull) return iris_string_from_ascii("NaN");
  if (bits == 0x8000000000000000ull) return iris_string_from_ascii("-0");
  if (bits == 0) return iris_string_from_ascii("+0");
  return iris_string_from_ascii("unexpected bits");
}
