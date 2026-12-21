#include "iris.h"

static iris_string *error_message(iris_value error) {
  return (iris_string *)iris_as_object(iris_fields(iris_as_object(error))[0]);
}

static iris_string *error_name(iris_value error) {
  return (iris_string *)iris_as_object(iris_fields(iris_as_object(error))[1]);
}

static iris_string *described(iris_value error) {
  iris_text text = {0};
  iris_text_push_string(&text, error_name(error));
  if (error_message(error)->length > 0) {
    iris_text_push_ascii(&text, ": ");
    iris_text_push_string(&text, error_message(error));
  }
  return iris_text_finish(&text);
}

iris_string *Effect_Exception__showErrorImpl(iris_value error) { return described(error); }

iris_value Effect_Exception__error(iris_string *message) {
  iris_string *name = iris_string_from_ascii("Error");
  iris_value error = iris_error_new(message, name);
  iris_drop_object(&name->header);
  return error;
}

iris_value Effect_Exception__errorWithCause(iris_string *message, iris_value cause) {
  (void)cause;
  return Effect_Exception__error(message);
}

iris_value Effect_Exception__errorWithName(iris_string *message, iris_string *name) {
  if (name->length == 0) return Effect_Exception__error(message);
  return iris_error_new(message, name);
}

iris_string *Effect_Exception__message(iris_value error) {
  iris_string *message = error_message(error);
  iris_dup_object(&message->header);
  return message;
}

iris_string *Effect_Exception__name(iris_value error) {
  iris_string *name = error_name(error);
  iris_dup_object(&name->header);
  return name;
}

iris_object *Effect_Exception__stackImpl(iris_value just, iris_value nothing, iris_value error) {
  (void)nothing;
  return iris_as_object(iris_call_1(iris_dup(just), iris_from_object(&described(error)->header)));
}

iris_value Effect_Exception__throwException(iris_value error) { iris_throw(iris_dup(error)); }

iris_value Effect_Exception__catchException(iris_object *handler_function, iris_object *action) {
  iris_handler handler;
  handler.previous = iris_current_handler;
  handler.error = IRIS_UNIT;
  iris_current_handler = &handler;
  if (setjmp(handler.buffer) == 0) {
    iris_dup_object(action);
    iris_value result = iris_call_0(iris_from_object(action));
    iris_current_handler = handler.previous;
    return result;
  }

  iris_current_handler = handler.previous;
  iris_dup_object(handler_function);
  iris_value recovery = iris_call_1(iris_from_object(handler_function), handler.error);
  return iris_call_0(recovery);
}
