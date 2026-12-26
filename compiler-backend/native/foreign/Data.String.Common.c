#include "iris.h"

static bool matches_at(const iris_string *string, const iris_string *pattern, uint64_t position) {
  const uint16_t *units = iris_string_units(string);
  const uint16_t *pattern_units = iris_string_units(pattern);
  if (position + pattern->length > string->length) return false;
  for (uint64_t index = 0; index < pattern->length; index++) {
    if (units[position + index] != pattern_units[index]) return false;
  }
  return true;
}

static int64_t index_from(const iris_string *string, const iris_string *pattern, uint64_t start) {
  for (uint64_t position = start; position + pattern->length <= string->length; position++) {
    if (matches_at(string, pattern, position)) return (int64_t)position;
  }
  return -1;
}

static void push_units(iris_text *text, const iris_string *string, uint64_t from, uint64_t to) {
  const uint16_t *units = iris_string_units(string);
  for (uint64_t index = from; index < to; index++) iris_text_push_unit(text, units[index]);
}

static void push_replacement(iris_text *text, const iris_string *replacement, const iris_string *string,
                             uint64_t position, uint64_t length) {
  const uint16_t *units = iris_string_units(replacement);
  for (uint64_t index = 0; index < replacement->length; index++) {
    uint16_t unit = units[index];
    uint16_t next = index + 1 < replacement->length ? units[index + 1] : 0;
    if (unit == '$' && next == '$') {
      iris_text_push_unit(text, '$');
      index++;
    } else if (unit == '$' && next == '&') {
      push_units(text, string, position, position + length);
      index++;
    } else if (unit == '$' && next == '`') {
      push_units(text, string, 0, position);
      index++;
    } else if (unit == '$' && next == '\'') {
      push_units(text, string, position + length, string->length);
      index++;
    } else {
      iris_text_push_unit(text, unit);
    }
  }
}

static iris_string *replace_matches(iris_string *pattern, iris_string *replacement, iris_string *string, bool all) {
  iris_text text = {0};
  uint64_t cursor = 0;
  for (;;) {
    int64_t found = index_from(string, pattern, cursor);
    if (found < 0) break;
    push_units(&text, string, cursor, (uint64_t)found);
    push_replacement(&text, replacement, string, (uint64_t)found, pattern->length);
    cursor = (uint64_t)found + pattern->length;
    if (!all) break;
    if (pattern->length == 0) {
      if (cursor >= string->length) break;
      iris_text_push_unit(&text, iris_string_units(string)[cursor]);
      cursor++;
    }
  }
  push_units(&text, string, cursor, string->length);
  return iris_text_finish(&text);
}

iris_string *Data_String_Common__replace(iris_string *pattern, iris_string *replacement, iris_string *string) {
  return replace_matches(pattern, replacement, string, false);
}

iris_string *Data_String_Common__replaceAll(iris_string *pattern, iris_string *replacement, iris_string *string) {
  return replace_matches(pattern, replacement, string, true);
}

static iris_string *substring(const iris_string *string, uint64_t from, uint64_t to) {
  const uint16_t *units = iris_string_units(string);
  iris_string *result = iris_string_new(to - from);
  for (uint64_t index = from; index < to; index++) result->units[index - from] = units[index];
  return result;
}

iris_array *Data_String_Common__split(iris_string *separator, iris_string *string) {
  if (separator->length == 0) {
    iris_array *result = iris_array_new(string->length);
    for (uint64_t index = 0; index < string->length; index++) {
      result->elements[index] = iris_from_object(&substring(string, index, index + 1)->header);
    }
    return result;
  }

  uint64_t count = 1;
  for (int64_t found = index_from(string, separator, 0); found >= 0;
       found = index_from(string, separator, (uint64_t)found + separator->length)) {
    count++;
  }
  iris_array *result = iris_array_new(count);
  uint64_t cursor = 0;
  for (uint64_t part = 0; part < count; part++) {
    int64_t found = part + 1 < count ? index_from(string, separator, cursor) : (int64_t)string->length;
    result->elements[part] = iris_from_object(&substring(string, cursor, (uint64_t)found)->header);
    cursor = (uint64_t)found + separator->length;
  }
  return result;
}

uint32_t iris_case_upper(uint32_t code_point, uint32_t mapped[3]);
uint32_t iris_case_lower(uint32_t code_point, uint32_t mapped[3]);
bool iris_case_cased(uint32_t code_point);
bool iris_case_ignorable(uint32_t code_point);

static uint32_t code_point_at(const iris_string *string, uint64_t index, uint64_t *width) {
  const uint16_t *units = iris_string_units(string);
  uint16_t unit = units[index];
  if (unit >= 0xD800 && unit <= 0xDBFF && index + 1 < string->length) {
    uint16_t low = units[index + 1];
    if (low >= 0xDC00 && low <= 0xDFFF) {
      *width = 2;
      return 0x10000 + (((uint32_t)unit - 0xD800) << 10) + ((uint32_t)low - 0xDC00);
    }
  }
  *width = 1;
  return unit;
}

static uint32_t code_point_before(const iris_string *string, uint64_t index, uint64_t *width) {
  const uint16_t *units = iris_string_units(string);
  uint16_t unit = units[index - 1];
  if (unit >= 0xDC00 && unit <= 0xDFFF && index >= 2) {
    uint16_t high = units[index - 2];
    if (high >= 0xD800 && high <= 0xDBFF) {
      *width = 2;
      return 0x10000 + (((uint32_t)high - 0xD800) << 10) + ((uint32_t)unit - 0xDC00);
    }
  }
  *width = 1;
  return unit;
}

static void push_code_point(iris_text *text, uint32_t code_point) {
  if (code_point < 0x10000) {
    iris_text_push_unit(text, (uint16_t)code_point);
    return;
  }

  uint32_t offset = code_point - 0x10000;
  iris_text_push_unit(text, (uint16_t)(0xD800 + (offset >> 10)));
  iris_text_push_unit(text, (uint16_t)(0xDC00 + (offset & 0x3FF)));
}

static bool cased_before(const iris_string *string, uint64_t index) {
  while (index > 0) {
    uint64_t width;
    uint32_t code_point = code_point_before(string, index, &width);
    index -= width;
    if (!iris_case_ignorable(code_point)) return iris_case_cased(code_point);
  }
  return false;
}

static bool cased_after(const iris_string *string, uint64_t index) {
  while (index < string->length) {
    uint64_t width;
    uint32_t code_point = code_point_at(string, index, &width);
    index += width;
    if (!iris_case_ignorable(code_point)) return iris_case_cased(code_point);
  }
  return false;
}

static bool final_sigma(const iris_string *string, uint64_t index) {
  return cased_before(string, index) && !cased_after(string, index + 1);
}

iris_string *Data_String_Common__toLower(iris_string *string) {
  iris_text text = {0};
  uint64_t index = 0;
  while (index < string->length) {
    uint64_t width;
    uint32_t code_point = code_point_at(string, index, &width);
    if (code_point == 0x3A3 && final_sigma(string, index)) {
      iris_text_push_unit(&text, 0x3C2);
    } else {
      uint32_t mapped[3];
      uint32_t count = iris_case_lower(code_point, mapped);
      for (uint32_t position = 0; position < count; position++) push_code_point(&text, mapped[position]);
    }
    index += width;
  }
  return iris_text_finish(&text);
}

iris_string *Data_String_Common__toUpper(iris_string *string) {
  iris_text text = {0};
  uint64_t index = 0;
  while (index < string->length) {
    uint64_t width;
    uint32_t mapped[3];
    uint32_t count = iris_case_upper(code_point_at(string, index, &width), mapped);
    for (uint32_t position = 0; position < count; position++) push_code_point(&text, mapped[position]);
    index += width;
  }
  return iris_text_finish(&text);
}

static uint16_t lower_unit(uint16_t unit) {
  uint32_t mapped[3];
  if (unit >= 0xD800 && unit <= 0xDFFF) return unit;
  if (iris_case_lower(unit, mapped) != 1 || mapped[0] > 0xFFFF) return unit;
  return (uint16_t)mapped[0];
}

static bool is_space(uint16_t unit) {
  return unit == ' ' || (unit >= 0x09 && unit <= 0x0D) || unit == 0xA0 || unit == 0x1680 ||
         (unit >= 0x2000 && unit <= 0x200A) || unit == 0x2028 || unit == 0x2029 || unit == 0x202F ||
         unit == 0x205F || unit == 0x3000 || unit == 0xFEFF;
}

iris_string *Data_String_Common__trim(iris_string *string) {
  const uint16_t *units = iris_string_units(string);
  uint64_t from = 0;
  uint64_t to = string->length;
  while (from < to && is_space(units[from])) from++;
  while (to > from && is_space(units[to - 1])) to--;
  return substring(string, from, to);
}

iris_string *Data_String_Common__joinWith(iris_string *separator, iris_array *strings) {
  iris_text text = {0};
  const uint16_t *separator_units = iris_string_units(separator);
  for (uint64_t index = 0; index < strings->length; index++) {
    for (uint64_t unit = 0; index > 0 && unit < separator->length; unit++) iris_text_push_unit(&text, separator_units[unit]);
    iris_text_push_string(&text, (iris_string *)iris_as_object(strings->elements[index]));
  }
  return iris_text_finish(&text);
}

static int32_t compare_folded(const iris_string *left, const iris_string *right) {
  const uint16_t *left_units = iris_string_units(left);
  const uint16_t *right_units = iris_string_units(right);
  uint64_t length = left->length < right->length ? left->length : right->length;
  for (uint64_t index = 0; index < length; index++) {
    uint16_t first = lower_unit(left_units[index]);
    uint16_t second = lower_unit(right_units[index]);
    if (first != second) return first < second ? -1 : 1;
  }
  if (left->length != right->length) return left->length < right->length ? -1 : 1;
  for (uint64_t index = 0; index < length; index++) {
    uint16_t first = left_units[index];
    uint16_t second = right_units[index];
    if (first != second) return lower_unit(first) == first ? -1 : 1;
  }
  return 0;
}

iris_object *Data_String_Common___localeCompare(iris_object *less, iris_object *equal, iris_object *greater,
                                                iris_string *left, iris_string *right) {
  int32_t order = compare_folded(left, right);
  iris_object *result = order < 0 ? less : order > 0 ? greater : equal;
  iris_dup_object(result);
  return result;
}
