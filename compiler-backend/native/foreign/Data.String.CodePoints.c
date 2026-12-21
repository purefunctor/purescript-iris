#include "iris.h"

static bool is_high(uint16_t unit) { return unit >= 0xD800 && unit <= 0xDBFF; }

static bool is_low(uint16_t unit) { return unit >= 0xDC00 && unit <= 0xDFFF; }

static uint64_t code_point_width(const iris_string *string, uint64_t index) {
  if (is_high(string->units[index]) && index + 1 < string->length && is_low(string->units[index + 1])) return 2;
  return 1;
}

static int32_t code_point_at(const iris_string *string, uint64_t index) {
  uint16_t unit = string->units[index];
  if (code_point_width(string, index) == 2) {
    return 0x10000 + ((unit - 0xD800) << 10) + (string->units[index + 1] - 0xDC00);
  }
  return unit;
}

static void push_code_point(iris_text *text, int32_t code_point) {
  if (code_point >= 0x10000) {
    iris_text_push_unit(text, (uint16_t)(0xD800 | (code_point - 0x10000) >> 10));
    iris_text_push_unit(text, (uint16_t)(0xDC00 | ((code_point - 0x10000) & 0x3FF)));
  } else {
    iris_text_push_unit(text, (uint16_t)code_point);
  }
}

int32_t Data_String_CodePoints___unsafeCodePointAt0(iris_object *fallback, iris_string *string) {
  (void)fallback;
  if (string->length == 0) iris_fail("Data.String.CodePoints.unsafeCodePointAt0: empty string");
  return code_point_at(string, 0);
}

iris_object *Data_String_CodePoints___codePointAt(iris_object *fallback, iris_value just, iris_value nothing,
                                                  iris_object *at0, int32_t index, iris_string *string) {
  (void)fallback;
  (void)at0;
  if (index < 0 || (uint64_t)index >= string->length) return iris_as_object(iris_dup(nothing));
  uint64_t position = 0;
  for (int32_t remaining = index; position < string->length; remaining--) {
    if (remaining == 0) {
      return iris_as_object(iris_call_1(iris_dup(just), iris_from_int(code_point_at(string, position))));
    }
    position += code_point_width(string, position);
  }
  return iris_as_object(iris_dup(nothing));
}

int32_t Data_String_CodePoints___countPrefix(iris_object *fallback, iris_object *at0, iris_object *predicate,
                                             iris_string *string) {
  (void)fallback;
  (void)at0;
  int32_t count = 0;
  for (uint64_t position = 0; position < string->length; position += code_point_width(string, position)) {
    iris_dup_object(predicate);
    iris_value code_point = iris_from_int(code_point_at(string, position));
    if (!iris_to_bool(iris_call_1(iris_from_object(predicate), code_point))) break;
    count++;
  }
  return count;
}

iris_string *Data_String_CodePoints___fromCodePointArray(iris_object *singleton, iris_array *code_points) {
  (void)singleton;
  iris_text text = {0};
  for (uint64_t index = 0; index < code_points->length; index++) {
    push_code_point(&text, iris_to_int(code_points->elements[index]));
  }
  return iris_text_finish(&text);
}

iris_string *Data_String_CodePoints___singleton(iris_object *fallback, int32_t code_point) {
  (void)fallback;
  iris_text text = {0};
  push_code_point(&text, code_point);
  return iris_text_finish(&text);
}

iris_string *Data_String_CodePoints___take(iris_object *fallback, int32_t count, iris_string *string) {
  (void)fallback;
  uint64_t position = 0;
  for (int32_t taken = 0; taken < count && position < string->length; taken++) {
    position += code_point_width(string, position);
  }
  iris_string *result = iris_string_new(position);
  for (uint64_t index = 0; index < position; index++) result->units[index] = string->units[index];
  return result;
}

iris_array *Data_String_CodePoints___toCodePointArray(iris_object *fallback, iris_object *at0, iris_string *string) {
  (void)fallback;
  (void)at0;
  uint64_t count = 0;
  for (uint64_t position = 0; position < string->length; position += code_point_width(string, position)) count++;
  iris_array *result = iris_array_new(count);
  uint64_t index = 0;
  for (uint64_t position = 0; position < string->length; position += code_point_width(string, position)) {
    result->elements[index++] = iris_from_int(code_point_at(string, position));
  }
  return result;
}
