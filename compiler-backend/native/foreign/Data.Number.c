#include "iris.h"

#include <math.h>
#include <stdlib.h>

double Data_Number__nan(void) { return NAN; }

double Data_Number__infinity(void) { return INFINITY; }

bool Data_Number__isNaN(double value) { return isnan(value); }

bool Data_Number__isFinite(double value) { return isfinite(value); }

static bool is_space(uint16_t unit) {
  return unit == ' ' || (unit >= 0x09 && unit <= 0x0D) || unit == 0xA0 || unit == 0x1680 ||
         (unit >= 0x2000 && unit <= 0x200A) || unit == 0x2028 || unit == 0x2029 || unit == 0x202F ||
         unit == 0x205F || unit == 0x3000 || unit == 0xFEFF;
}

static bool is_digit(uint16_t unit) { return unit >= '0' && unit <= '9'; }

iris_object *Data_Number__fromStringImpl(iris_string *string, iris_object *is_finite, iris_value just,
                                         iris_value nothing) {
  (void)is_finite;
  uint64_t index = 0;
  while (index < string->length && is_space(string->units[index])) index++;

  char *buffer = malloc(string->length + 2);
  if (buffer == NULL) iris_fail("out of memory");
  uint64_t length = 0;
  if (index < string->length && (string->units[index] == '+' || string->units[index] == '-')) {
    buffer[length++] = (char)string->units[index++];
  }
  uint64_t digits = 0;
  while (index < string->length && is_digit(string->units[index])) {
    buffer[length++] = (char)string->units[index++];
    digits++;
  }
  if (index < string->length && string->units[index] == '.') {
    buffer[length++] = '.';
    index++;
    while (index < string->length && is_digit(string->units[index])) {
      buffer[length++] = (char)string->units[index++];
      digits++;
    }
  }
  if (digits > 0 && index < string->length && (string->units[index] == 'e' || string->units[index] == 'E')) {
    uint64_t exponent = index + 1;
    if (exponent < string->length && (string->units[exponent] == '+' || string->units[exponent] == '-')) exponent++;
    if (exponent < string->length && is_digit(string->units[exponent])) {
      for (uint64_t position = index; position < exponent; position++) buffer[length++] = (char)string->units[position];
      index = exponent;
      while (index < string->length && is_digit(string->units[index])) buffer[length++] = (char)string->units[index++];
    }
  }
  buffer[length] = '\0';
  double value = digits > 0 ? strtod(buffer, NULL) : NAN;
  free(buffer);

  if (!isfinite(value)) return iris_as_object(iris_dup(nothing));
  return iris_as_object(iris_call_1(iris_dup(just), iris_from_number(value)));
}

double Data_Number__abs(double value) { return fabs(value); }
double Data_Number__acos(double value) { return acos(value); }
double Data_Number__asin(double value) { return asin(value); }
double Data_Number__atan(double value) { return atan(value); }
double Data_Number__atan2(double y, double x) { return atan2(y, x); }
double Data_Number__ceil(double value) { return ceil(value); }
double Data_Number__cos(double value) { return cos(value); }
double Data_Number__exp(double value) { return exp(value); }
double Data_Number__floor(double value) { return floor(value); }
double Data_Number__log(double value) { return log(value); }

double Data_Number__max(double left, double right) {
  if (isnan(left) || isnan(right)) return NAN;
  if (left == 0 && right == 0) return signbit(left) && signbit(right) ? -0.0 : 0.0;
  return left > right ? left : right;
}

double Data_Number__min(double left, double right) {
  if (isnan(left) || isnan(right)) return NAN;
  if (left == 0 && right == 0) return signbit(left) || signbit(right) ? -0.0 : 0.0;
  return left < right ? left : right;
}

double Data_Number__pow(double base, double exponent) {
  if (isnan(exponent) || ((base == 1 || base == -1) && isinf(exponent))) return NAN;
  return pow(base, exponent);
}

double Data_Number__remainder(double left, double right) { return fmod(left, right); }

double Data_Number__round(double value) {
  if (!isfinite(value) || value == 0) return value;
  double result = floor(value + 0.5);
  if (value - floor(value) < 0.5 && result > value) result -= 1;
  if (result == 0 && value < 0) return -0.0;
  return result;
}

double Data_Number__sign(double value) {
  if (isnan(value) || value == 0) return value;
  return value < 0 ? -1 : 1;
}

double Data_Number__sin(double value) { return sin(value); }
double Data_Number__sqrt(double value) { return sqrt(value); }
double Data_Number__tan(double value) { return tan(value); }
double Data_Number__trunc(double value) { return trunc(value); }
