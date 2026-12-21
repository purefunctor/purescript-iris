#include "iris.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

typedef struct {
  char *label;
  size_t length;
  double start;
} iris_console_timer;

static size_t iris_console_group_depth = 0;
static iris_console_timer *iris_console_timers = NULL;
static size_t iris_console_timer_count = 0;
static size_t iris_console_timer_capacity = 0;

static void iris_console_write_utf8(FILE *stream, const char *text, size_t length) {
  size_t start = 0;
  for (;;) {
    const char *newline = memchr(text + start, '\n', length - start);
    size_t end = newline == NULL ? length : (size_t)(newline - text);
    for (size_t level = 0; level < iris_console_group_depth; level++) {
      fputs("  ", stream);
    }
    fwrite(text + start, 1, end - start, stream);
    fputc('\n', stream);
    if (newline == NULL) {
      break;
    }
    start = end + 1;
  }
}

static iris_value iris_console_write(FILE *stream, iris_string *message) {
  size_t length;
  char *text = iris_string_to_utf8(message, &length);
  iris_console_write_utf8(stream, text, length);
  free(text);
  return IRIS_UNIT;
}

iris_value Effect_Console__log(iris_string *message) { return iris_console_write(stdout, message); }

iris_value Effect_Console__info(iris_string *message) { return iris_console_write(stdout, message); }

iris_value Effect_Console__debug(iris_string *message) { return iris_console_write(stdout, message); }

iris_value Effect_Console__warn(iris_string *message) {
  fflush(stdout);
  return iris_console_write(stderr, message);
}

iris_value Effect_Console__error(iris_string *message) {
  fflush(stdout);
  return iris_console_write(stderr, message);
}

static double iris_console_now(void) {
  struct timespec now;
  clock_gettime(CLOCK_MONOTONIC, &now);
  return (double)now.tv_sec * 1000.0 + (double)now.tv_nsec / 1000000.0;
}

static iris_console_timer *iris_console_find_timer(const char *label, size_t length) {
  for (size_t index = 0; index < iris_console_timer_count; index++) {
    iris_console_timer *timer = &iris_console_timers[index];
    if (timer->length == length && memcmp(timer->label, label, length) == 0) {
      return timer;
    }
  }
  return NULL;
}

static void iris_console_warn_label(const char *format, const char *label, size_t length, const char *method) {
  fflush(stdout);
  fputs("Warning: ", stderr);
  fprintf(stderr, format, (int)length, label, method);
  fputc('\n', stderr);
}

static void iris_console_format_time(char *buffer, size_t size, double milliseconds) {
  if (milliseconds >= 60000.0) {
    long hours = (long)(milliseconds / 3600000.0);
    double remainder = milliseconds - (double)hours * 3600000.0;
    long minutes = (long)(remainder / 60000.0);
    double seconds = (remainder - (double)minutes * 60000.0) / 1000.0;
    if (hours != 0) {
      snprintf(buffer, size, "%ld:%02ld:%06.3f (h:mm:ss.mmm)", hours, minutes, seconds);
    } else {
      snprintf(buffer, size, "%ld:%06.3f (m:ss.mmm)", minutes, seconds);
    }
    return;
  }

  if (milliseconds >= 1000.0) {
    snprintf(buffer, size, "%.3fs", milliseconds / 1000.0);
    return;
  }

  snprintf(buffer, size, "%.3f", milliseconds);
  size_t length = strlen(buffer);
  while (buffer[length - 1] == '0') {
    length--;
  }
  if (buffer[length - 1] == '.') {
    length--;
  }
  snprintf(buffer + length, size - length, "ms");
}

static void iris_console_print_elapsed(iris_console_timer *timer) {
  char elapsed[64];
  iris_console_format_time(elapsed, sizeof elapsed, iris_console_now() - timer->start);

  size_t length = timer->length + 2 + strlen(elapsed);
  char *line = malloc(length);
  if (line == NULL) {
    iris_fail("out of memory");
  }
  memcpy(line, timer->label, timer->length);
  memcpy(line + timer->length, ": ", 2);
  memcpy(line + timer->length + 2, elapsed, strlen(elapsed));
  iris_console_write_utf8(stdout, line, length);
  free(line);
}

iris_value Effect_Console__time(iris_string *label) {
  size_t length;
  char *text = iris_string_to_utf8(label, &length);

  if (iris_console_find_timer(text, length) != NULL) {
    iris_console_warn_label("Label '%.*s' already exists for console.%s()", text, length, "time");
    free(text);
    return IRIS_UNIT;
  }

  if (iris_console_timer_count == iris_console_timer_capacity) {
    size_t capacity = iris_console_timer_capacity == 0 ? 4 : iris_console_timer_capacity * 2;
    iris_console_timer *timers = realloc(iris_console_timers, capacity * sizeof *timers);
    if (timers == NULL) {
      iris_fail("out of memory");
    }
    iris_console_timers = timers;
    iris_console_timer_capacity = capacity;
  }

  iris_console_timers[iris_console_timer_count++] = (iris_console_timer){text, length, iris_console_now()};
  return IRIS_UNIT;
}

iris_value Effect_Console__timeLog(iris_string *label) {
  size_t length;
  char *text = iris_string_to_utf8(label, &length);
  iris_console_timer *timer = iris_console_find_timer(text, length);

  if (timer == NULL) {
    iris_console_warn_label("No such label '%.*s' for console.%s()", text, length, "timeLog");
  } else {
    iris_console_print_elapsed(timer);
  }

  free(text);
  return IRIS_UNIT;
}

iris_value Effect_Console__timeEnd(iris_string *label) {
  size_t length;
  char *text = iris_string_to_utf8(label, &length);
  iris_console_timer *timer = iris_console_find_timer(text, length);

  if (timer == NULL) {
    iris_console_warn_label("No such label '%.*s' for console.%s()", text, length, "timeEnd");
    free(text);
    return IRIS_UNIT;
  }

  iris_console_print_elapsed(timer);
  free(timer->label);
  *timer = iris_console_timers[--iris_console_timer_count];
  if (iris_console_timer_count == 0) {
    free(iris_console_timers);
    iris_console_timers = NULL;
    iris_console_timer_capacity = 0;
  }

  free(text);
  return IRIS_UNIT;
}

iris_value Effect_Console__clear(void) {
  const char *terminal = getenv("TERM");
  if (isatty(STDOUT_FILENO) && (terminal == NULL || strcmp(terminal, "dumb") != 0)) {
    fputs("\x1b[1;1H\x1b[0J", stdout);
  }
  return IRIS_UNIT;
}

iris_value Effect_Console__group(iris_string *label) {
  iris_console_write(stdout, label);
  iris_console_group_depth++;
  return IRIS_UNIT;
}

iris_value Effect_Console__groupCollapsed(iris_string *label) { return Effect_Console__group(label); }

iris_value Effect_Console__groupEnd(void) {
  if (iris_console_group_depth > 0) {
    iris_console_group_depth--;
  }
  return IRIS_UNIT;
}
