#include "iris.h"

uint32_t Data_String_Unsafe__charAt(int32_t index, iris_string *string) {
  if (index < 0 || (uint64_t)index >= string->length) iris_fail("Data.String.Unsafe.charAt: Invalid index.");
  return iris_string_units(string)[index];
}

uint32_t Data_String_Unsafe__char(iris_string *string) {
  if (string->length != 1) iris_fail("Data.String.Unsafe.char: Expected string of length 1.");
  return iris_string_units(string)[0];
}
