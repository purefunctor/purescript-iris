#include "iris.h"

static bool matches_at(const iris_string *string, const iris_string *pattern, uint64_t position) {
  if (position + pattern->length > string->length) return false;
  for (uint64_t index = 0; index < pattern->length; index++) {
    if (string->units[position + index] != pattern->units[index]) return false;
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
  for (uint64_t index = from; index < to; index++) iris_text_push_unit(text, string->units[index]);
}

static void push_replacement(iris_text *text, const iris_string *replacement, const iris_string *string,
                             uint64_t position, uint64_t length) {
  for (uint64_t index = 0; index < replacement->length; index++) {
    uint16_t unit = replacement->units[index];
    uint16_t next = index + 1 < replacement->length ? replacement->units[index + 1] : 0;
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
      iris_text_push_unit(&text, string->units[cursor]);
      cursor++;
      if (cursor == string->length) {
        push_replacement(&text, replacement, string, cursor, 0);
        break;
      }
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
  iris_string *result = iris_string_new(to - from);
  for (uint64_t index = from; index < to; index++) result->units[index - from] = string->units[index];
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

static uint16_t lower_unit(uint16_t unit) {
  if ((unit >= 'A' && unit <= 'Z') || (unit >= 0xC0 && unit <= 0xDE && unit != 0xD7)) return unit + 0x20;
  if (unit >= 0x391 && unit <= 0x3A9 && unit != 0x3A2) return unit + 0x20;
  if (unit >= 0x410 && unit <= 0x42F) return unit + 0x20;
  if (unit >= 0x400 && unit <= 0x40F) return unit + 0x50;
  if (unit == 0x178) return 0xFF;
  if (((unit >= 0x100 && unit <= 0x12F) || (unit >= 0x132 && unit <= 0x137) || (unit >= 0x14A && unit <= 0x177)) &&
      unit % 2 == 0) {
    return unit + 1;
  }
  if (((unit >= 0x139 && unit <= 0x147) || (unit >= 0x179 && unit <= 0x17D)) && unit % 2 == 1) return unit + 1;
  return unit;
}

static uint16_t upper_unit(uint16_t unit) {
  if ((unit >= 'a' && unit <= 'z') || (unit >= 0xE0 && unit <= 0xFE && unit != 0xF7)) return unit - 0x20;
  if (unit >= 0x3B1 && unit <= 0x3C9 && unit != 0x3C2) return unit - 0x20;
  if (unit == 0x3C2) return 0x3A3;
  if (unit >= 0x430 && unit <= 0x44F) return unit - 0x20;
  if (unit >= 0x450 && unit <= 0x45F) return unit - 0x50;
  if (unit == 0xFF) return 0x178;
  if (unit == 0xB5) return 0x39C;
  if (((unit >= 0x101 && unit <= 0x12F) || (unit >= 0x133 && unit <= 0x137) || (unit >= 0x14B && unit <= 0x177)) &&
      unit % 2 == 1) {
    return unit - 1;
  }
  if (((unit >= 0x13A && unit <= 0x148) || (unit >= 0x17A && unit <= 0x17E)) && unit % 2 == 0) return unit - 1;
  return unit;
}

iris_string *Data_String_Common__toLower(iris_string *string) {
  iris_string *result = iris_string_new(string->length);
  for (uint64_t index = 0; index < string->length; index++) result->units[index] = lower_unit(string->units[index]);
  return result;
}

iris_string *Data_String_Common__toUpper(iris_string *string) {
  iris_text text = {0};
  for (uint64_t index = 0; index < string->length; index++) {
    if (string->units[index] == 0xDF) {
      iris_text_push_ascii(&text, "SS");
    } else {
      iris_text_push_unit(&text, upper_unit(string->units[index]));
    }
  }
  return iris_text_finish(&text);
}

static bool is_space(uint16_t unit) {
  return unit == ' ' || (unit >= 0x09 && unit <= 0x0D) || unit == 0xA0 || unit == 0x1680 ||
         (unit >= 0x2000 && unit <= 0x200A) || unit == 0x2028 || unit == 0x2029 || unit == 0x202F ||
         unit == 0x205F || unit == 0x3000 || unit == 0xFEFF;
}

iris_string *Data_String_Common__trim(iris_string *string) {
  uint64_t from = 0;
  uint64_t to = string->length;
  while (from < to && is_space(string->units[from])) from++;
  while (to > from && is_space(string->units[to - 1])) to--;
  return substring(string, from, to);
}

iris_string *Data_String_Common__joinWith(iris_string *separator, iris_array *strings) {
  iris_text text = {0};
  for (uint64_t index = 0; index < strings->length; index++) {
    if (index > 0) iris_text_push_string(&text, separator);
    iris_text_push_string(&text, (iris_string *)iris_as_object(strings->elements[index]));
  }
  return iris_text_finish(&text);
}

static int32_t compare_folded(const iris_string *left, const iris_string *right) {
  uint64_t length = left->length < right->length ? left->length : right->length;
  for (uint64_t index = 0; index < length; index++) {
    uint16_t first = lower_unit(left->units[index]);
    uint16_t second = lower_unit(right->units[index]);
    if (first != second) return first < second ? -1 : 1;
  }
  if (left->length != right->length) return left->length < right->length ? -1 : 1;
  for (uint64_t index = 0; index < length; index++) {
    uint16_t first = left->units[index];
    uint16_t second = right->units[index];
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
