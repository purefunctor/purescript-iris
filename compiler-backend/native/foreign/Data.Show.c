#include "iris.h"

#include <stdio.h>

iris_string *Data_Show__showIntImpl(int32_t value) {
  char text[16];
  int length = snprintf(text, sizeof text, "%d", value);
  return iris_string_from_utf8(text, (size_t)length);
}

iris_string *Data_Show__showNumberImpl(double value) {
  iris_string *shown = iris_number_to_string(value);
  for (uint64_t index = 0; index < shown->length; index++) {
    uint16_t unit = shown->units[index];
    if (unit == '.' || unit == 'e' || unit == 'N' || unit == 'I') return shown;
  }

  iris_text text = {0};
  iris_text_push_string(&text, shown);
  iris_text_push_ascii(&text, ".0");
  iris_drop_object(&shown->header);
  return iris_text_finish(&text);
}

static const char *iris_show_escape(uint16_t unit) {
  switch (unit) {
  case 0x07:
    return "a";
  case '\b':
    return "b";
  case '\f':
    return "f";
  case '\n':
    return "n";
  case '\r':
    return "r";
  case '\t':
    return "t";
  case '\v':
    return "v";
  default:
    return NULL;
  }
}

static void iris_push_decimal(iris_text *text, uint32_t value) {
  char digits[16];
  snprintf(digits, sizeof digits, "%u", value);
  iris_text_push_ascii(text, digits);
}

iris_string *Data_Show__showCharImpl(uint32_t character) {
  uint16_t unit = (uint16_t)character;
  iris_text text = {0};
  iris_text_push_unit(&text, '\'');
  if (unit < 0x20 || unit == 0x7F) {
    const char *escape = iris_show_escape(unit);
    iris_text_push_unit(&text, '\\');
    if (escape != NULL) {
      iris_text_push_ascii(&text, escape);
    } else {
      iris_push_decimal(&text, unit);
    }
  } else {
    if (unit == '\'' || unit == '\\') iris_text_push_unit(&text, '\\');
    iris_text_push_unit(&text, unit);
  }
  iris_text_push_unit(&text, '\'');
  return iris_text_finish(&text);
}

iris_string *Data_Show__showStringImpl(iris_string *string) {
  const uint16_t *units = iris_string_units(string);
  iris_text text = {0};
  iris_text_push_unit(&text, '"');
  for (uint64_t index = 0; index < string->length; index++) {
    uint16_t unit = units[index];
    if (unit == '"' || unit == '\\') {
      iris_text_push_unit(&text, '\\');
      iris_text_push_unit(&text, unit);
      continue;
    }
    if (unit >= 0x20 && unit != 0x7F) {
      iris_text_push_unit(&text, unit);
      continue;
    }

    const char *escape = iris_show_escape(unit);
    iris_text_push_unit(&text, '\\');
    if (escape != NULL) {
      iris_text_push_ascii(&text, escape);
      continue;
    }
    iris_push_decimal(&text, unit);
    uint64_t next = index + 1;
    if (next < string->length && units[next] >= '0' && units[next] <= '9') {
      iris_text_push_ascii(&text, "\\&");
    }
  }
  iris_text_push_unit(&text, '"');
  return iris_text_finish(&text);
}

iris_string *Data_Show__showArrayImpl(iris_object *show, iris_array *array) {
  IRIS_TEXT text = {0};
  iris_text_push_unit(&text, '[');
  for (uint64_t index = 0; index < array->length; index++) {
    if (index != 0) iris_text_push_unit(&text, ',');
    iris_dup_object(show);
    iris_value shown = iris_call_1(iris_from_object(show), iris_dup(array->elements[index]));
    iris_text_push_string(&text, (iris_string *)iris_as_object(shown));
    iris_drop(shown);
  }
  iris_text_push_unit(&text, ']');
  return iris_text_finish(&text);
}
