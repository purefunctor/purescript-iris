#include "iris.h"

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { EXACT_DIGITS = 800 };

typedef struct decimal {
  char digits[EXACT_DIGITS + 2];
  int count;
  int exponent;
} decimal;

static int significant_digits(double magnitude) {
  if (magnitude == 0) return 1;

  int binary_exponent;
  double fraction = frexp(magnitude, &binary_exponent);
  uint64_t mantissa = (uint64_t)ldexp(fraction, 53);
  int exponent = binary_exponent - 53;
  while ((mantissa & 1) == 0) {
    mantissa >>= 1;
    exponent++;
  }

  int digits = (int)floor(log10(magnitude)) + 2 + (exponent < 0 ? -exponent : 0);
  if (digits < 1) return 1;
  if (digits > EXACT_DIGITS) return EXACT_DIGITS;
  return digits;
}

static void exact_decimal(double value, decimal *result) {
  char buffer[EXACT_DIGITS + 16];
  snprintf(buffer, sizeof buffer, "%.*e", significant_digits(fabs(value)) - 1, fabs(value));
  result->count = 0;
  char *cursor = buffer;
  for (; *cursor != 'e'; cursor++) {
    if (*cursor != '.') result->digits[result->count++] = *cursor;
  }
  result->exponent = atoi(cursor + 1);
  while (result->count > 1 && result->digits[result->count - 1] == '0') result->count--;
  result->digits[result->count] = '\0';
}

static void round_to(decimal *number, int keep) {
  if (keep < 0) {
    number->count = 1;
    number->digits[0] = '0';
    number->digits[1] = '\0';
    number->exponent = 0;
    return;
  }
  if (keep >= number->count) {
    for (int index = number->count; index < keep; index++) number->digits[index] = '0';
    number->count = keep;
    number->digits[keep] = '\0';
    return;
  }

  bool up = number->digits[keep] >= '5';
  number->count = keep;
  for (int index = keep - 1; up && index >= 0; index--) {
    if (number->digits[index] == '9') {
      number->digits[index] = '0';
    } else {
      number->digits[index]++;
      up = false;
    }
  }
  if (up) {
    memmove(number->digits + 1, number->digits, (size_t)number->count);
    number->digits[0] = '1';
    number->count++;
    number->exponent++;
    if (keep > 0) number->count--;
  }
  number->digits[number->count] = '\0';
}

static iris_string *special(double value) {
  if (isnan(value)) return iris_string_from_ascii("NaN");
  return iris_string_from_ascii(value < 0 ? "-Infinity" : "Infinity");
}

static void push_exponent(iris_text *text, int exponent) {
  char buffer[16];
  snprintf(buffer, sizeof buffer, "e%c%d", exponent < 0 ? '-' : '+', exponent < 0 ? -exponent : exponent);
  iris_text_push_ascii(text, buffer);
}

static iris_string *exponential(double value, int fraction) {
  decimal number;
  exact_decimal(value, &number);
  if (value == 0) number.exponent = 0;
  round_to(&number, fraction + 1);
  iris_text text = {0};
  if (value < 0) iris_text_push_unit(&text, '-');
  iris_text_push_unit(&text, (uint16_t)number.digits[0]);
  if (fraction > 0) iris_text_push_unit(&text, '.');
  for (int index = 1; index <= fraction; index++) iris_text_push_unit(&text, (uint16_t)number.digits[index]);
  push_exponent(&text, number.exponent);
  return iris_text_finish(&text);
}

static iris_string *fixed(double value, int fraction) {
  decimal number;
  exact_decimal(value, &number);
  if (value == 0) number.exponent = 0;
  int integer_digits = number.exponent + 1;
  round_to(&number, integer_digits + fraction);
  integer_digits = number.exponent + 1;

  iris_text text = {0};
  if (value < 0) iris_text_push_unit(&text, '-');
  if (integer_digits <= 0) {
    iris_text_push_unit(&text, '0');
  } else {
    for (int index = 0; index < integer_digits; index++) {
      iris_text_push_unit(&text, index < number.count ? (uint16_t)number.digits[index] : '0');
    }
  }
  if (fraction > 0) iris_text_push_unit(&text, '.');
  for (int index = 0; index < fraction; index++) {
    int position = integer_digits + index;
    iris_text_push_unit(&text, position >= 0 && position < number.count ? (uint16_t)number.digits[position] : '0');
  }
  return iris_text_finish(&text);
}

iris_string *Data_Number_Format__toFixedNative(int32_t fraction, double value) {
  if (!isfinite(value)) return special(value);
  if (fabs(value) >= 1e21) return iris_number_to_string(value);
  return fixed(value, fraction);
}

iris_string *Data_Number_Format__toExponentialNative(int32_t fraction, double value) {
  if (!isfinite(value)) return special(value);
  return exponential(value, fraction);
}

iris_string *Data_Number_Format__toPrecisionNative(int32_t precision, double value) {
  if (!isfinite(value)) return special(value);
  decimal number;
  exact_decimal(value, &number);
  if (value == 0) number.exponent = 0;
  round_to(&number, precision);
  if (number.exponent < -6 || number.exponent >= precision) return exponential(value, precision - 1);
  return fixed(value, precision - 1 - number.exponent);
}

iris_string *Data_Number_Format__toString(double value) { return iris_number_to_string(value); }
