#include "iris.h"

#include <math.h>

static int32_t to_int32(double value) {
  if (!isfinite(value)) return 0;
  double truncated = trunc(value);
  double wrapped = fmod(truncated, 4294967296.0);
  if (wrapped < 0) wrapped += 4294967296.0;
  return (int32_t)(uint32_t)wrapped;
}

iris_object *Data_Int__fromNumberImpl(iris_value just, iris_value nothing, double number) {
  if ((double)to_int32(number) != number) return iris_as_object(iris_dup(nothing));
  return iris_as_object(iris_call_1(iris_dup(just), iris_from_int((int32_t)number)));
}

double Data_Int__toNumber(int32_t value) { return value; }

static int digit_value(uint16_t unit) {
  if (unit >= '0' && unit <= '9') return unit - '0';
  if (unit >= 'a' && unit <= 'z') return unit - 'a' + 10;
  if (unit >= 'A' && unit <= 'Z') return unit - 'A' + 10;
  return 99;
}

iris_object *Data_Int__fromStringAsImpl(iris_value just, iris_value nothing, int32_t radix, iris_string *string) {
  const uint16_t *units = iris_string_units(string);
  uint64_t index = 0;
  bool negative = false;
  if (index < string->length && (units[index] == '+' || units[index] == '-')) {
    negative = units[index] == '-';
    index++;
  }
  if (index == string->length) return iris_as_object(iris_dup(nothing));

  double value = 0;
  for (; index < string->length; index++) {
    int digit = digit_value(units[index]);
    if (digit >= radix) return iris_as_object(iris_dup(nothing));
    value = value * radix + digit;
  }
  if (negative) value = -value;
  if (value < -2147483648.0 || value > 2147483647.0) return iris_as_object(iris_dup(nothing));
  return iris_as_object(iris_call_1(iris_dup(just), iris_from_int((int32_t)value)));
}

iris_string *Data_Int__toStringAs(int32_t radix, int32_t value) {
  char digits[40];
  int length = 0;
  int64_t magnitude = value < 0 ? -(int64_t)value : value;
  do {
    int digit = (int)(magnitude % radix);
    digits[length++] = (char)(digit < 10 ? '0' + digit : 'a' + digit - 10);
    magnitude /= radix;
  } while (magnitude > 0);
  if (value < 0) digits[length++] = '-';

  iris_string *result = iris_string_new((uint64_t)length);
  for (int index = 0; index < length; index++) result->units[index] = (uint16_t)digits[length - 1 - index];
  return result;
}

int32_t Data_Int__quot(int32_t left, int32_t right) {
  if (right == 0) return 0;
  if (left == INT32_MIN && right == -1) return INT32_MIN;
  return left / right;
}

int32_t Data_Int__rem(int32_t left, int32_t right) {
  if (right == 0 || right == -1) return 0;
  return left % right;
}

int32_t Data_Int__pow(int32_t base, int32_t exponent) { return to_int32(pow(base, exponent)); }
