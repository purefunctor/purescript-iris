#include "iris.h"

#include <stdio.h>
#include <stdlib.h>

static iris_value iris_console_write(FILE *stream, iris_string *message) {
  size_t length;
  char *text = iris_string_to_utf8(message, &length);
  fwrite(text, 1, length, stream);
  fputc('\n', stream);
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
