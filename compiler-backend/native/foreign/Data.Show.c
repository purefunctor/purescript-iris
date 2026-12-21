#include "iris.h"

#include <stdio.h>

iris_string *Data_Show__showIntImpl(int32_t value) {
  char text[16];
  int length = snprintf(text, sizeof text, "%d", value);
  return iris_string_from_utf8(text, (size_t)length);
}
