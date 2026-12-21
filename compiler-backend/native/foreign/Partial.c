#include "iris.h"

iris_value Partial___crashWith(iris_string *message) {
  iris_string *name = iris_string_from_ascii("Error");
  iris_value error = iris_error_new(message, name);
  iris_drop_object(&name->header);
  iris_throw(error);
}
