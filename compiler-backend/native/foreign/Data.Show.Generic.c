#include "iris.h"

iris_string *Data_Show_Generic__intercalate(iris_string *separator, iris_array *strings) {
  iris_text text = {0};
  for (uint64_t index = 0; index < strings->length; index++) {
    if (index != 0) iris_text_push_string(&text, separator);
    iris_text_push_string(&text, (iris_string *)iris_as_object(strings->elements[index]));
  }
  return iris_text_finish(&text);
}
