#include "Foreign.Object.h"

#include <math.h>
#include <stdio.h>

#define JSON_NULL (IRIS_INTEGER_TAG | 2)

typedef enum json_kind { KIND_NULL, KIND_BOOLEAN, KIND_NUMBER, KIND_STRING, KIND_ARRAY, KIND_OBJECT } json_kind;

static json_kind kind_of(iris_value value) {
  if (value == JSON_NULL) return KIND_NULL;
  if (value >= IRIS_INTEGER_TAG) return KIND_BOOLEAN;
  if (!iris_is_object(value)) return KIND_NUMBER;
  switch (IRIS_KIND(iris_as_object(value))) {
  case IRIS_KIND_STRING: return KIND_STRING;
  case IRIS_KIND_ARRAY: return KIND_ARRAY;
  default: return KIND_OBJECT;
  }
}

typedef uint16_t units8 __attribute__((vector_size(16)));

static uint64_t plain_run(const uint16_t *units, uint64_t position, uint64_t length, bool printing) {
  for (; position + 8 <= length; position += 8) {
    units8 block;
    memcpy(&block, units + position, sizeof block);
    units8 stop = (units8)(block == '"') | (units8)(block == '\\') | (units8)(block < 0x20);
    if (printing) stop |= (units8)((block & 0xF800) == 0xD800);
    if (__builtin_reduce_or(stop)) break;
  }
  for (; position < length; position++) {
    uint16_t unit = units[position];
    if (unit == '"' || unit == '\\' || unit < 0x20 || (printing && (unit & 0xF800) == 0xD800)) break;
  }
  return position;
}

static void push_units(iris_text *text, const uint16_t *units, uint64_t count) {
  if (count == 0) return;
  if (text->length + count > text->capacity) {
    uint64_t capacity = text->capacity ? text->capacity : 16;
    while (capacity < text->length + count) capacity *= 2;
    text->units = realloc(text->units, 2 * capacity);
    if (text->units == NULL) iris_fail("out of memory");
    text->capacity = capacity;
  }
  memcpy(text->units + text->length, units, 2 * count);
  text->length += count;
}

typedef struct json_reader {
  const uint16_t *units;
  uint64_t length;
  uint64_t position;
} json_reader;

static void skip_space(json_reader *reader) {
  while (reader->position < reader->length) {
    uint16_t unit = reader->units[reader->position];
    if (unit != ' ' && unit != '\t' && unit != '\n' && unit != '\r') return;
    reader->position++;
  }
}

static int peek(const json_reader *reader) {
  return reader->position < reader->length ? reader->units[reader->position] : -1;
}

static bool accept(json_reader *reader, const char *word) {
  uint64_t position = reader->position;
  for (; *word; word++, position++) {
    if (position >= reader->length || reader->units[position] != (uint16_t)*word) return false;
  }
  reader->position = position;
  return true;
}

static bool digits(json_reader *reader) {
  uint64_t start = reader->position;
  while (peek(reader) >= '0' && peek(reader) <= '9') reader->position++;
  return reader->position > start;
}

static bool read_number(json_reader *reader, iris_value *result) {
  uint64_t start = reader->position;
  bool negative = accept(reader, "-");
  uint64_t first = reader->position;
  if (!accept(reader, "0") && !digits(reader)) return false;
  uint64_t point = reader->position;
  bool fraction = accept(reader, ".");
  if (fraction && !digits(reader)) return false;
  bool exponent = accept(reader, "e") || accept(reader, "E");
  if (exponent) {
    if (!accept(reader, "+")) accept(reader, "-");
    if (!digits(reader)) return false;
  } else if (reader->position - first - fraction <= 16) {
    static const double powers[] = {1, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15};
    uint64_t mantissa = 0;
    for (uint64_t index = first; index < reader->position; index++) {
      if (index != point) mantissa = mantissa * 10 + (reader->units[index] - '0');
    }
    if (mantissa < (1ull << 53)) {
      uint64_t scale = reader->position - point - fraction;
      double value = (double)mantissa / powers[scale];
      *result = iris_from_number(negative ? -value : value);
      return true;
    }
  }

  uint64_t count = reader->position - start;
  char small[64];
  char *text = count < sizeof small ? small : malloc(count + 1);
  if (text == NULL) iris_fail("out of memory");
  for (uint64_t index = 0; index < count; index++) text[index] = (char)reader->units[start + index];
  text[count] = '\0';
  *result = iris_from_number(strtod(text, NULL));
  if (text != small) free(text);
  return true;
}

static int hex_digit(int unit) {
  if (unit >= '0' && unit <= '9') return unit - '0';
  if (unit >= 'a' && unit <= 'f') return unit - 'a' + 10;
  if (unit >= 'A' && unit <= 'F') return unit - 'A' + 10;
  return -1;
}

static bool read_string(json_reader *reader, iris_value *result) {
  if (!accept(reader, "\"")) return false;
  uint64_t start = reader->position;
  uint64_t end = plain_run(reader->units, start, reader->length, false);
  if (end < reader->length && reader->units[end] == '"') {
    iris_string *string = iris_string_new(end - start);
    memcpy(string->units, reader->units + start, 2 * (end - start));
    reader->position = end + 1;
    *result = iris_from_object(&string->header);
    return true;
  }
  IRIS_TEXT text = {0};
  for (;;) {
    push_units(&text, reader->units + reader->position, end - reader->position);
    reader->position = end;
    int unit = peek(reader);
    if (unit < 0x20) return false;
    reader->position++;
    if (unit == '"') break;
    if (unit == '\\') {
      int escape = peek(reader);
      reader->position++;
      switch (escape) {
      case '"': case '\\': case '/': unit = escape; break;
      case 'b': unit = '\b'; break;
      case 'f': unit = '\f'; break;
      case 'n': unit = '\n'; break;
      case 'r': unit = '\r'; break;
      case 't': unit = '\t'; break;
      case 'u':
        unit = 0;
        for (int index = 0; index < 4; index++, reader->position++) {
          int digit = hex_digit(peek(reader));
          if (digit < 0) return false;
          unit = unit * 16 + digit;
        }
        break;
      default: return false;
      }
    }
    iris_text_push_unit(&text, (uint16_t)unit);
    end = plain_run(reader->units, reader->position, reader->length, false);
  }
  *result = iris_from_object(&iris_text_finish(&text)->header);
  return true;
}

static bool read_scalar(json_reader *reader, iris_value *result) {
  int unit = peek(reader);
  if (unit == '"') return read_string(reader, result);
  if (unit == '-' || (unit >= '0' && unit <= '9')) return read_number(reader, result);
  if (accept(reader, "null")) *result = JSON_NULL;
  else if (accept(reader, "true")) *result = iris_from_bool(true);
  else if (accept(reader, "false")) *result = iris_from_bool(false);
  else return false;
  return true;
}

typedef struct json_frame {
  bool object;
  iris_buffer items;
  iris_value fields;
  iris_value key;
} json_frame;

static iris_value finish_items(json_frame *frame) {
  iris_value result = iris_from_object(&iris_buffer_finish(&frame->items)->header);
  iris_buffer_release(&frame->items);
  return result;
}

static bool read_key(json_reader *reader, json_frame *frame) {
  skip_space(reader);
  if (!read_string(reader, &frame->key)) return false;
  skip_space(reader);
  return accept(reader, ":");
}

static bool read_document(json_reader *reader, iris_value *result) {
  json_frame *frames = NULL;
  size_t depth = 0, capacity = 0;
  iris_value value = IRIS_UNIT;
  for (;;) {
    skip_space(reader);
    bool array = accept(reader, "[");
    if (array || accept(reader, "{")) {
      if (depth == capacity) {
        capacity = capacity ? capacity * 2 : 16;
        frames = realloc(frames, capacity * sizeof *frames);
        if (frames == NULL) iris_fail("out of memory");
      }
      json_frame *frame = &frames[depth++];
      *frame = (json_frame){.object = !array, .fields = array ? IRIS_UNIT : object_empty(), .key = IRIS_UNIT};
      skip_space(reader);
      if (!accept(reader, array ? "]" : "}")) {
        if (!array && !read_key(reader, frame)) goto fail;
        continue;
      }
      depth--;
      value = array ? finish_items(frame) : frame->fields;
    } else if (!read_scalar(reader, &value)) {
      goto fail;
    }

    for (;;) {
      skip_space(reader);
      if (depth == 0) {
        free(frames);
        if (reader->position != reader->length) {
          iris_drop(value);
          return false;
        }
        *result = value;
        return true;
      }
      json_frame *frame = &frames[depth - 1];
      if (frame->object) {
        object_insert(frame->fields, (iris_string *)iris_as_object(frame->key), value);
        iris_drop(iris_take(&frame->key));
      } else {
        iris_buffer_push(&frame->items, value);
      }
      if (accept(reader, ",")) {
        if (frame->object && !read_key(reader, frame)) goto fail;
        break;
      }
      if (!accept(reader, frame->object ? "}" : "]")) goto fail;
      depth--;
      value = frame->object ? frame->fields : finish_items(frame);
    }
  }

fail:
  while (depth > 0) {
    json_frame *frame = &frames[--depth];
    iris_drop(frame->fields);
    iris_drop(frame->key);
    iris_buffer_release(&frame->items);
  }
  free(frames);
  return false;
}

static void push_quoted(iris_text *text, const iris_string *string) {
  const uint16_t *units = iris_string_units(string);
  static const char hex[] = "0123456789abcdef";
  iris_text_push_unit(text, '"');
  for (uint64_t index = 0; index < string->length; index++) {
    uint64_t run = plain_run(units, index, string->length, true);
    push_units(text, units + index, run - index);
    index = run;
    if (index == string->length) break;
    uint16_t unit = units[index];
    const char *escape = unit == '"' ? "\\\"" : unit == '\\' ? "\\\\" : unit == '\b' ? "\\b" : unit == '\f' ? "\\f"
                       : unit == '\n' ? "\\n" : unit == '\r' ? "\\r" : unit == '\t' ? "\\t" : NULL;
    bool high = unit >= 0xD800 && unit < 0xDC00;
    bool paired = high && index + 1 < string->length && units[index + 1] >= 0xDC00 && units[index + 1] < 0xE000;
    if (escape != NULL) {
      iris_text_push_ascii(text, escape);
    } else if (paired) {
      iris_text_push_unit(text, unit);
      iris_text_push_unit(text, units[++index]);
    } else {
      iris_text_push_ascii(text, "\\u");
      for (int shift = 12; shift >= 0; shift -= 4) iris_text_push_unit(text, (uint16_t)hex[(unit >> shift) & 15]);
    }
  }
  iris_text_push_unit(text, '"');
}

typedef struct print_frame {
  iris_array *items;
  uint64_t position;
  bool object;
} print_frame;

static void break_line(iris_text *text, bool indented, size_t depth) {
  if (!indented) return;
  iris_text_push_unit(text, '\n');
  for (size_t index = 0; index < depth; index++) iris_text_push_ascii(text, "  ");
}

static iris_string *print_json(iris_value value, bool indented) {
  iris_text text = {0};
  print_frame *frames = NULL;
  size_t depth = 0, capacity = 0;
  for (;;) {
    json_kind kind = kind_of(value);
    if (kind == KIND_ARRAY || kind == KIND_OBJECT) {
      iris_array *items = kind == KIND_ARRAY ? (iris_array *)iris_as_object(value) : object_entries(value);
      if (items->length == 0) {
        iris_text_push_ascii(&text, kind == KIND_ARRAY ? "[]" : "{}");
      } else {
        if (depth == capacity) {
          capacity = capacity ? capacity * 2 : 16;
          frames = realloc(frames, capacity * sizeof *frames);
          if (frames == NULL) iris_fail("out of memory");
        }
        frames[depth++] = (print_frame){items, 0, kind == KIND_OBJECT};
        iris_text_push_unit(&text, kind == KIND_ARRAY ? '[' : '{');
      }
    } else if (kind == KIND_STRING) {
      push_quoted(&text, (iris_string *)iris_as_object(value));
    } else if (kind == KIND_NUMBER && isfinite(iris_to_number(value))) {
      iris_string *number = iris_number_to_string(iris_to_number(value));
      iris_text_push_string(&text, number);
      iris_drop_object(&number->header);
    } else {
      iris_text_push_ascii(&text, kind != KIND_BOOLEAN ? "null" : iris_to_bool(value) ? "true" : "false");
    }

    while (depth > 0 && frames[depth - 1].position == frames[depth - 1].items->length) {
      depth--;
      break_line(&text, indented, depth);
      iris_text_push_unit(&text, frames[depth].object ? '}' : ']');
    }
    if (depth == 0) break;

    print_frame *frame = &frames[depth - 1];
    if (frame->position > 0) iris_text_push_unit(&text, ',');
    break_line(&text, indented, depth);
    if (frame->object) {
      push_quoted(&text, (iris_string *)iris_as_object(frame->items->elements[frame->position++]));
      iris_text_push_ascii(&text, indented ? ": " : ":");
    }
    value = frame->items->elements[frame->position++];
  }
  free(frames);
  return iris_text_finish(&text);
}

iris_value JSON___null(void) { return JSON_NULL; }
iris_value JSON__fromBoolean(bool value) { return iris_from_bool(value); }
iris_value JSON__fromInt(int32_t value) { return iris_from_number(value); }
iris_value JSON__fromString(iris_string *value) { return iris_dup(iris_from_object(&value->header)); }
iris_value JSON__fromJArray(iris_value value) { return iris_dup(value); }
iris_value JSON__fromJObject(iris_value value) { return iris_dup(value); }
iris_string *JSON__print(iris_value value) { return print_json(value, false); }
iris_string *JSON__printIndented(iris_value value) { return print_json(value, true); }

iris_value JSON_Internal___parse(iris_value left, iris_value right, iris_string *source) {
  json_reader reader = {iris_string_units(source), source->length, 0};
  iris_value value;
  if (read_document(&reader, &value)) return iris_call_1(iris_dup(right), value);
  char message[64];
  snprintf(message, sizeof message, reader.position >= reader.length ? "Unexpected end of JSON input" : "Unexpected token in JSON at position %llu",
           (unsigned long long)reader.position);
  return iris_call_1(iris_dup(left), iris_from_object(&iris_string_from_ascii(message)->header));
}

iris_value JSON_Internal___fromNumberWithDefault(int32_t fallback, double value) {
  return iris_from_number(isfinite(value) ? value : fallback);
}

iris_value JSON_Internal___case(iris_object *null, iris_object *boolean, iris_object *number, iris_object *string,
                                iris_object *array, iris_object *object, iris_value value) {
  iris_object *handlers[] = {null, boolean, number, string, array, object};
  json_kind kind = kind_of(value);
  return iris_call_1(iris_dup(iris_from_object(handlers[kind])), kind == KIND_NULL ? IRIS_UNIT : iris_dup(value));
}

iris_array *JSON_Internal__toArray(iris_value value) { return (iris_array *)iris_as_object(iris_dup(value)); }
iris_value JSON_Internal__fromArray(iris_array *value) { return iris_dup(iris_from_object(&value->header)); }

iris_value JSON_Internal___fromEntries(iris_value first, iris_value second, iris_array *entries) {
  IRIS_OWNED result = object_empty();
  for (uint64_t index = 0; index < entries->length; index++) {
    IRIS_OWNED key = iris_call_1(iris_dup(first), iris_dup(entries->elements[index]));
    iris_value item = iris_call_1(iris_dup(second), iris_dup(entries->elements[index]));
    object_insert(result, (iris_string *)iris_as_object(key), item);
  }
  return iris_take(&result);
}

iris_value JSON_Internal___insert(iris_string *key, iris_value item, iris_value object) {
  iris_value result = object_empty();
  object_insert(result, key, iris_dup(item));
  iris_array *entries = object_entries(object);
  for (uint64_t position = 0; position < entries->length / 2; position++) {
    object_insert(result, entry_key(entries, position), iris_dup(entry_value(entries, position)));
  }
  return result;
}

iris_value JSON_Internal___delete(iris_string *key, iris_value object) {
  if (lookup_position(object, key) == UINT64_MAX) return iris_dup(object);
  iris_value result = object_copy(object);
  object_remove(result, key);
  return result;
}

iris_array *JSON_Internal___entries(iris_object *tuple, iris_value object) {
  return object_to_array_with_key(tuple, object);
}

iris_value JSON_Internal___lookup(iris_value nothing, iris_value just, iris_string *key, iris_value object) {
  return object_lookup(nothing, iris_as_object(just), key, object);
}

iris_value JSON_Internal__empty(void) { return iris_from_object(&iris_array_new(0)->header); }
int32_t JSON_Internal__length(iris_value value) { return (int32_t)((iris_array *)iris_as_object(value))->length; }

iris_value JSON_Internal___index(iris_value nothing, iris_value just, int32_t index, iris_value value) {
  iris_array *array = (iris_array *)iris_as_object(value);
  if (index < 0 || (uint64_t)index >= array->length) return iris_dup(nothing);
  return iris_call_1(iris_dup(just), iris_dup(array->elements[index]));
}

iris_value JSON_Internal___append(iris_value left, iris_value right) {
  iris_array *first = (iris_array *)iris_as_object(left), *second = (iris_array *)iris_as_object(right);
  iris_array *result = iris_array_new(first->length + second->length);
  for (uint64_t index = 0; index < first->length; index++) result->elements[index] = iris_dup(first->elements[index]);
  for (uint64_t index = 0; index < second->length; index++) result->elements[first->length + index] = iris_dup(second->elements[index]);
  return iris_from_object(&result->header);
}

bool JSON_Internal__isNull(iris_value value) { return value == JSON_NULL; }

iris_value JSON_Array__singleton(iris_value value) {
  iris_array *result = iris_array_new(1);
  result->elements[0] = iris_dup(value);
  return iris_from_object(&result->header);
}

iris_value JSON_Object__empty(void) { return object_empty(); }
