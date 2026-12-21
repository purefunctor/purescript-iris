#include "iris.h"

int32_t Main__addSynonym(int32_t x, int32_t y) { return x + y; }

iris_string *Main__showWith(iris_record *dictionary, iris_value value) {
  (void)value;
  return iris_string_from_ascii("dictionary");
}
