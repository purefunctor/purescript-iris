#include "iris.h"
#include "cutils.h"
#include "libregexp.h"

#include <limits.h>
#include <stdlib.h>
#include <string.h>

static const char flag_letters[] = "gimsuy";
static const int flag_bits[] = {LRE_FLAG_GLOBAL, LRE_FLAG_IGNORECASE, LRE_FLAG_MULTILINE,
                                LRE_FLAG_DOTALL, LRE_FLAG_UNICODE, LRE_FLAG_STICKY};

bool lre_check_stack_overflow(void *opaque, size_t size) {
  uintptr_t used = (uintptr_t)opaque - (uintptr_t)__builtin_frame_address(0);
  return used + size > 256 * 1024;
}

int lre_check_timeout(void *opaque) { return 0; }

void *lre_realloc(void *opaque, void *memory, size_t size) {
  if (size != 0) return realloc(memory, size);
  free(memory);
  return NULL;
}

typedef struct regex {
  iris_foreign foreign;
  uint8_t *code;
  iris_string *source;
  int flags;
  uint64_t last_index;
} regex;

typedef struct matcher {
  uint8_t *code;
  uint8_t **captures;
  int count;
  iris_string *subject;
  const uint16_t *units;
  bool unicode;
} matcher;

static void matcher_release(matcher *matcher) { free(matcher->captures); }
#define MATCHER __attribute__((cleanup(matcher_release))) matcher

static regex *regex_of(iris_value value) { return (regex *)iris_as_object(value); }

static matcher matcher_new(const regex *self, iris_string *subject) {
  if (subject->length > INT_MAX / 2) iris_fail("regular expression input too long");
  size_t slots = (size_t)lre_get_alloc_count(self->code);
  matcher result = {
    .code = self->code,
    .captures = malloc(sizeof(uint8_t *) * slots),
    .count = lre_get_capture_count(self->code),
    .subject = subject,
    .units = iris_string_units(subject),
    .unicode = self->flags & LRE_FLAG_UNICODE,
  };
  if (result.captures == NULL) iris_fail("out of memory");
  return result;
}

static bool run(matcher *matcher, uint64_t index) {
  iris_string *subject = matcher->subject;
  if (index > subject->length) return false;
  int result = lre_exec(matcher->captures, matcher->code, (const uint8_t *)matcher->units,
                        (int)index, (int)subject->length, 1, __builtin_frame_address(0));
  if (result < 0) iris_fail("regular expression execution failed");
  return result == 1;
}

static uint64_t bound(const matcher *matcher, int slot) {
  return (uint64_t)((const uint16_t *)matcher->captures[slot] - matcher->units);
}

static uint64_t start_of(const matcher *matcher) { return bound(matcher, 0); }

static uint64_t end_of(const matcher *matcher) { return bound(matcher, 1); }

static bool captured(const matcher *matcher, int group) {
  return matcher->captures[2 * group] != NULL && matcher->captures[2 * group + 1] != NULL;
}

static iris_string *slice(const iris_string *string, uint64_t from, uint64_t to) {
  iris_string *result = iris_string_new(to - from);
  memcpy(result->units, iris_string_units(string) + from, 2 * (to - from));
  return result;
}

static iris_value group_text(const matcher *matcher, int group) {
  return iris_from_object(&slice(matcher->subject, bound(matcher, 2 * group), bound(matcher, 2 * group + 1))->header);
}

static iris_value group_maybe(const matcher *matcher, int group, iris_value just, iris_value nothing) {
  return captured(matcher, group) ? iris_call_1(iris_dup(just), group_text(matcher, group)) : iris_dup(nothing);
}

static uint64_t advance(const matcher *matcher, uint64_t index) {
  const iris_string *subject = matcher->subject;
  const uint16_t *units = matcher->units;
  bool pair = matcher->unicode && index + 1 < subject->length && is_hi_surrogate(units[index]) &&
              is_lo_surrogate(units[index + 1]);
  return index + (pair ? 2 : 1);
}

static bool run_once(regex *regex, matcher *matcher) {
  bool sticky = regex->flags & LRE_FLAG_STICKY;
  bool matched = run(matcher, sticky ? regex->last_index : 0);
  if (sticky) regex->last_index = matched ? end_of(matcher) : 0;
  return matched;
}

static void push_range(iris_text *text, const uint16_t *units, uint64_t from, uint64_t to) {
  for (; from < to; from++) iris_text_push_unit(text, units[from]);
}

static uint8_t *compile(const iris_string *pattern, int flags, char message[64]) {
  const uint16_t *units = iris_string_units(pattern);
  if (pattern->length > INT_MAX / 4) {
    strcpy(message, "Pattern too long");
    return NULL;
  }
  char *bytes = malloc(4 * pattern->length + 1);
  if (bytes == NULL) iris_fail("out of memory");
  size_t size = 0;
  for (uint64_t index = 0; index < pattern->length; index++) {
    uint32_t code = units[index];
    if ((flags & LRE_FLAG_UNICODE) && is_hi_surrogate(code) && index + 1 < pattern->length &&
        is_lo_surrogate(units[index + 1])) {
      code = from_surrogate(code, units[++index]);
    }
    size += utf8_encode((uint8_t *)bytes + size, code);
  }
  bytes[size] = '\0';
  int length;
  uint8_t *code = lre_compile(&length, message, 64, bytes, size, flags, __builtin_frame_address(0));
  free(bytes);
  return code;
}

static void regex_release(iris_foreign *foreign, iris_release_context *context) {
  regex *self = (regex *)foreign;
  free(self->code);
  iris_release_value(context, iris_from_object(&self->source->header));
}

iris_object *Data_String_Regex__regexImpl(iris_object *left, iris_object *right, iris_string *pattern, iris_string *letters) {
  int flags = 0;
  for (uint64_t index = 0; index < letters->length; index++) {
    const char *found = strchr(flag_letters, (char)iris_string_units(letters)[index]);
    if (found != NULL && *found) flags |= flag_bits[found - flag_letters];
  }
  char message[64];
  uint8_t *code = compile(pattern, flags, message);
  if (code == NULL) {
    iris_text text = {0};
    iris_text_push_ascii(&text, "Invalid regular expression: /");
    iris_text_push_string(&text, pattern);
    iris_text_push_unit(&text, '/');
    iris_text_push_string(&text, letters);
    iris_text_push_ascii(&text, ": ");
    iris_text_push_ascii(&text, message);
    return iris_as_object(iris_call_1(iris_dup(iris_from_object(left)), iris_from_object(&iris_text_finish(&text)->header)));
  }
  regex *self = (regex *)iris_foreign_new(sizeof(regex), regex_release);
  self->code = code;
  self->flags = flags;
  self->last_index = 0;
  iris_dup_object(&pattern->header);
  self->source = pattern;
  return iris_as_object(iris_call_1(iris_dup(iris_from_object(right)), iris_from_object(&self->foreign.header)));
}

iris_string *Data_String_Regex__source(iris_value value) {
  const iris_string *pattern = regex_of(value)->source;
  const uint16_t *units = iris_string_units(pattern);
  iris_text text = {0};
  if (pattern->length == 0) iris_text_push_ascii(&text, "(?:)");
  bool class = false, escaped = false;
  for (uint64_t index = 0; index < pattern->length; index++) {
    uint16_t unit = units[index];
    const char *line = unit == '\n' ? "n" : unit == '\r' ? "r" : unit == 0x2028 ? "u2028" : unit == 0x2029 ? "u2029" : NULL;
    if (line != NULL) {
      if (!escaped) iris_text_push_unit(&text, '\\');
      iris_text_push_ascii(&text, line);
      escaped = false;
      continue;
    }
    if (!escaped && !class && unit == '/') iris_text_push_unit(&text, '\\');
    if (!escaped && unit == '[') class = true;
    if (!escaped && unit == ']') class = false;
    escaped = !escaped && unit == '\\';
    iris_text_push_unit(&text, unit);
  }
  return iris_text_finish(&text);
}

iris_string *Data_String_Regex__showRegexImpl(iris_value value) {
  int flags = regex_of(value)->flags;
  iris_string *source = Data_String_Regex__source(value);
  iris_text text = {0};
  iris_text_push_unit(&text, '/');
  iris_text_push_string(&text, source);
  iris_drop_object(&source->header);
  iris_text_push_unit(&text, '/');
  for (int index = 0; index < 6; index++) {
    if (flags & flag_bits[index]) iris_text_push_unit(&text, (uint16_t)flag_letters[index]);
  }
  return iris_text_finish(&text);
}

iris_record *Data_String_Regex__flagsImpl(iris_value value) {
  static iris_record_layout layout;
  static const char *const names[] = {"global", "ignoreCase", "multiline", "dotAll", "unicode", "sticky"};
  iris_value values[6];
  for (int index = 0; index < 6; index++) values[index] = iris_from_bool(regex_of(value)->flags & flag_bits[index]);
  return iris_record_build(&layout, 6, names, values);
}

bool Data_String_Regex__test(iris_value value, iris_string *subject) {
  regex *self = regex_of(value);
  MATCHER matcher = matcher_new(self, subject);
  return run(&matcher, self->last_index);
}

iris_object *Data_String_Regex___match(iris_value just, iris_value nothing, iris_value value, iris_string *subject) {
  regex *self = regex_of(value);
  MATCHER matcher = matcher_new(self, subject);
  if (!(self->flags & LRE_FLAG_GLOBAL)) {
    if (!run_once(self, &matcher)) return iris_as_object(iris_dup(nothing));
    IRIS_ARRAY_BUILDER groups = iris_array_builder_new((uint64_t)matcher.count);
    for (int group = 0; group < matcher.count; group++) iris_array_builder_push(&groups, group_maybe(&matcher, group, just, nothing));
    return iris_as_object(iris_call_1(iris_dup(just), iris_from_object(&iris_array_builder_finish(&groups)->header)));
  }
  self->last_index = 0;
  IRIS_BUFFER matches = {0};
  for (uint64_t index = 0; run(&matcher, index);) {
    iris_buffer_push(&matches, group_maybe(&matcher, 0, just, nothing));
    index = end_of(&matcher) == start_of(&matcher) ? advance(&matcher, end_of(&matcher)) : end_of(&matcher);
  }
  if (matches.length == 0) return iris_as_object(iris_dup(nothing));
  return iris_as_object(iris_call_1(iris_dup(just), iris_from_object(&iris_buffer_finish(&matches)->header)));
}

typedef void (*expand)(iris_text *text, const matcher *matcher, void *context);

static iris_string *replace_with(iris_value value, iris_string *subject, expand expand, void *context) {
  regex *self = regex_of(value);
  MATCHER matcher = matcher_new(self, subject);
  IRIS_TEXT text = {0};
  uint64_t copied = 0;
  bool global = self->flags & LRE_FLAG_GLOBAL;
  if (global) self->last_index = 0;
  for (uint64_t index = 0; global ? run(&matcher, index) : run_once(self, &matcher);) {
    uint64_t start = start_of(&matcher), end = end_of(&matcher);
    if (start >= copied) {
      push_range(&text, matcher.units, copied, start);
      expand(&text, &matcher, context);
      copied = end;
    }
    if (!global) break;
    index = end == start ? advance(&matcher, end) : end;
  }
  push_range(&text, matcher.units, copied, subject->length);
  return iris_text_finish(&text);
}

static int named_group(const matcher *matcher, const iris_string *template, uint64_t from, uint64_t to) {
  const char *name = lre_get_groupnames(matcher->code);
  for (int group = 1; group < matcher->count; group++, name += strlen(name) + LRE_GROUP_NAME_TRAILER_LEN) {
    if (*name == '\0' || !captured(matcher, group)) continue;
    iris_string *decoded = iris_string_from_utf8(name, strlen(name));
    const uint16_t *units = iris_string_units(template) + from;
    bool equal = decoded->length == to - from && memcmp(decoded->units, units, 2 * decoded->length) == 0;
    iris_drop_object(&decoded->header);
    if (equal) return group;
  }
  return 0;
}

static void push_group(iris_text *text, const matcher *matcher, int group) {
  if (captured(matcher, group)) push_range(text, matcher->units, bound(matcher, 2 * group), bound(matcher, 2 * group + 1));
}

static void expand_template(iris_text *text, const matcher *matcher, void *context) {
  const iris_string *template = context;
  const uint16_t *units = iris_string_units(template);
  uint64_t length = template->length;
  for (uint64_t index = 0; index < length; index++) {
    uint16_t next = index + 1 < length ? units[index + 1] : 0;
    if (units[index] != '$' || next == 0) {
      iris_text_push_unit(text, units[index]);
    } else if (next == '$') {
      iris_text_push_unit(text, '$');
      index++;
    } else if (next == '&') {
      push_group(text, matcher, 0);
      index++;
    } else if (next == '`') {
      push_range(text, matcher->units, 0, start_of(matcher));
      index++;
    } else if (next == '\'') {
      push_range(text, matcher->units, end_of(matcher), matcher->subject->length);
      index++;
    } else if (next >= '0' && next <= '9') {
      int one = next - '0';
      int two = index + 2 < length && units[index + 2] >= '0' && units[index + 2] <= '9' ? one * 10 + units[index + 2] - '0' : 0;
      if (two > 0 && two < matcher->count) {
        push_group(text, matcher, two);
        index += 2;
      } else if (one > 0 && one < matcher->count) {
        push_group(text, matcher, one);
        index++;
      } else {
        iris_text_push_unit(text, '$');
      }
    } else if (next == '<' && lre_get_groupnames(matcher->code) != NULL) {
      uint64_t close = index + 2;
      while (close < length && units[close] != '>') close++;
      if (close == length) {
        iris_text_push_unit(text, '$');
        continue;
      }
      int group = named_group(matcher, template, index + 2, close);
      if (group) push_group(text, matcher, group);
      index = close;
    } else {
      iris_text_push_unit(text, '$');
    }
  }
}

iris_string *Data_String_Regex__replace(iris_value value, iris_string *template, iris_string *subject) {
  return replace_with(value, subject, expand_template, template);
}

typedef struct callback { iris_value just, nothing, function; } callback;

static void expand_callback(iris_text *text, const matcher *matcher, void *context) {
  callback *callback = context;
  IRIS_ARRAY_BUILDER groups = iris_array_builder_new((uint64_t)matcher->count - 1);
  for (int group = 1; group < matcher->count; group++) {
    iris_array_builder_push(&groups, group_maybe(matcher, group, callback->just, callback->nothing));
  }
  iris_value partial = iris_call_1(iris_dup(callback->function), group_text(matcher, 0));
  IRIS_OWNED result = iris_call_1(partial, iris_from_object(&iris_array_builder_finish(&groups)->header));
  iris_text_push_string(text, (iris_string *)iris_as_object(result));
}

iris_string *Data_String_Regex___replaceBy(iris_value just, iris_value nothing, iris_value value, iris_object *function, iris_string *subject) {
  callback context = {just, nothing, iris_from_object(function)};
  return replace_with(value, subject, expand_callback, &context);
}

iris_object *Data_String_Regex___search(iris_value just, iris_value nothing, iris_value value, iris_string *subject) {
  MATCHER matcher = matcher_new(regex_of(value), subject);
  if (!run(&matcher, 0)) return iris_as_object(iris_dup(nothing));
  return iris_as_object(iris_call_1(iris_dup(just), iris_from_int((int32_t)start_of(&matcher))));
}

iris_array *Data_String_Regex__split(iris_value value, iris_string *subject) {
  regex *self = regex_of(value);
  MATCHER matcher = matcher_new(self, subject);
  IRIS_BUFFER parts = {0};
  uint64_t length = subject->length, piece = 0, index = 0;
  if (length == 0 && run(&matcher, 0)) return iris_buffer_finish(&parts);
  while (index < length) {
    if (!run(&matcher, index)) {
      if (!(self->flags & LRE_FLAG_STICKY)) break;
      index = advance(&matcher, index);
      continue;
    }
    uint64_t start = start_of(&matcher), end = end_of(&matcher);
    if (start >= length) break;
    if (end == piece || start < index) {
      index = advance(&matcher, index > start ? index : start);
      continue;
    }
    iris_buffer_push(&parts, iris_from_object(&slice(subject, piece, start)->header));
    for (int group = 1; group < matcher.count; group++) {
      iris_buffer_push(&parts, captured(&matcher, group) ? group_text(&matcher, group) : iris_from_object(&iris_string_new(0)->header));
    }
    piece = index = end;
  }
  iris_buffer_push(&parts, iris_from_object(&slice(subject, piece, length)->header));
  return iris_buffer_finish(&parts);
}
