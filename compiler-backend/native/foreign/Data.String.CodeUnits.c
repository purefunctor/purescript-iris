#include "iris.h"

static iris_string *substring(iris_string *string, uint64_t from, uint64_t to) {
  uint64_t length = to > from ? to - from : 0;
  iris_string *result = iris_string_new(length);
  for (uint64_t index = 0; index < length; index++) result->units[index] = string->units[from + index];
  return result;
}

static uint64_t clamp(int64_t value, uint64_t length) {
  if (value < 0) return 0;
  return (uint64_t)value > length ? length : (uint64_t)value;
}

static uint64_t relative(int32_t value, uint64_t length) {
  if (value < 0) return clamp((int64_t)length + value, length);
  return clamp(value, length);
}

static bool matches_at(iris_string *string, iris_string *pattern, uint64_t position) {
  if (position + pattern->length > string->length) return false;
  for (uint64_t index = 0; index < pattern->length; index++) {
    if (string->units[position + index] != pattern->units[index]) return false;
  }
  return true;
}

static int64_t index_from(iris_string *string, iris_string *pattern, uint64_t start) {
  for (uint64_t position = start; position + pattern->length <= string->length; position++) {
    if (matches_at(string, pattern, position)) return (int64_t)position;
  }
  return -1;
}

static int64_t last_index_from(iris_string *string, iris_string *pattern, uint64_t start) {
  if (pattern->length > string->length) return -1;
  uint64_t position = start > string->length - pattern->length ? string->length - pattern->length : start;
  for (;;) {
    if (matches_at(string, pattern, position)) return (int64_t)position;
    if (position == 0) return -1;
    position--;
  }
}

static iris_object *just_int(iris_value just, iris_value nothing, int64_t value) {
  if (value < 0) return iris_as_object(iris_dup(nothing));
  return iris_as_object(iris_call_1(iris_dup(just), iris_from_int((int32_t)value)));
}

iris_string *Data_String_CodeUnits__singleton(uint32_t character) {
  iris_string *result = iris_string_new(1);
  result->units[0] = (uint16_t)character;
  return result;
}

iris_string *Data_String_CodeUnits__fromCharArray(iris_array *characters) {
  iris_string *result = iris_string_new(characters->length);
  for (uint64_t index = 0; index < characters->length; index++) {
    result->units[index] = (uint16_t)(uint32_t)characters->elements[index];
  }
  return result;
}

iris_array *Data_String_CodeUnits__toCharArray(iris_string *string) {
  iris_array *result = iris_array_new(string->length);
  for (uint64_t index = 0; index < string->length; index++) {
    result->elements[index] = IRIS_INTEGER_TAG | string->units[index];
  }
  return result;
}

iris_object *Data_String_CodeUnits___charAt(iris_value just, iris_value nothing, int32_t index, iris_string *string) {
  if (index < 0 || (uint64_t)index >= string->length) return iris_as_object(iris_dup(nothing));
  return iris_as_object(iris_call_1(iris_dup(just), IRIS_INTEGER_TAG | string->units[index]));
}

iris_object *Data_String_CodeUnits___toChar(iris_value just, iris_value nothing, iris_string *string) {
  if (string->length != 1) return iris_as_object(iris_dup(nothing));
  return iris_as_object(iris_call_1(iris_dup(just), IRIS_INTEGER_TAG | string->units[0]));
}

int32_t Data_String_CodeUnits__length(iris_string *string) { return (int32_t)string->length; }

int32_t Data_String_CodeUnits__countPrefix(iris_object *predicate, iris_string *string) {
  uint64_t index = 0;
  while (index < string->length) {
    iris_dup_object(predicate);
    if (!iris_to_bool(iris_call_1(iris_from_object(predicate), IRIS_INTEGER_TAG | string->units[index]))) break;
    index++;
  }
  return (int32_t)index;
}

iris_object *Data_String_CodeUnits___indexOf(iris_value just, iris_value nothing, iris_string *pattern,
                                             iris_string *string) {
  return just_int(just, nothing, index_from(string, pattern, 0));
}

iris_object *Data_String_CodeUnits___indexOfStartingAt(iris_value just, iris_value nothing, iris_string *pattern,
                                                       int32_t start, iris_string *string) {
  if (start < 0 || (uint64_t)start > string->length) return iris_as_object(iris_dup(nothing));
  return just_int(just, nothing, index_from(string, pattern, (uint64_t)start));
}

iris_object *Data_String_CodeUnits___lastIndexOf(iris_value just, iris_value nothing, iris_string *pattern,
                                                 iris_string *string) {
  return just_int(just, nothing, last_index_from(string, pattern, string->length));
}

iris_object *Data_String_CodeUnits___lastIndexOfStartingAt(iris_value just, iris_value nothing, iris_string *pattern,
                                                           int32_t start, iris_string *string) {
  return just_int(just, nothing, last_index_from(string, pattern, clamp(start, string->length)));
}

iris_string *Data_String_CodeUnits__take(int32_t count, iris_string *string) {
  return substring(string, 0, clamp(count, string->length));
}

iris_string *Data_String_CodeUnits__drop(int32_t count, iris_string *string) {
  return substring(string, clamp(count, string->length), string->length);
}

iris_string *Data_String_CodeUnits__slice(int32_t start, int32_t end, iris_string *string) {
  return substring(string, relative(start, string->length), relative(end, string->length));
}

iris_record *Data_String_CodeUnits__splitAt(int32_t index, iris_string *string) {
  static iris_record_layout layout;
  static const char *const names[] = {"before", "after"};
  uint64_t split = clamp(index, string->length);
  iris_string *before = substring(string, 0, split);
  iris_string *after = substring(string, split, string->length);
  iris_value values[] = {iris_from_object(&before->header), iris_from_object(&after->header)};
  return iris_record_build(&layout, 2, names, values);
}
