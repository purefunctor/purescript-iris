#include "iris.h"

#include <stdlib.h>

static uint32_t string_label(iris_string *name) {
  size_t length;
  char *bytes = iris_string_to_utf8(name, &length);
  uint32_t label = iris_label(bytes);
  free(bytes);
  return label;
}

static iris_record *without_label(iris_record *record, uint32_t label) {
  uint32_t slot = iris_record_slot(record, label);
  if (slot == UINT32_MAX) return record;

  uint32_t count = record->shape->count;
  uint32_t *labels = malloc(sizeof(uint32_t) * count);
  if (labels == NULL) iris_fail("out of memory");
  uint32_t total = 0;
  for (uint32_t index = 0; index < count; index++) {
    if (index != slot) labels[total++] = record->shape->labels[index];
  }
  iris_record *result = iris_record_new(iris_shape_intern(total, labels));
  free(labels);

  for (uint32_t index = 0, target = 0; index < count; index++) {
    if (index != slot) result->values[target++] = iris_dup(record->values[index]);
  }
  iris_drop_object(&record->header);
  return result;
}

iris_record *Record_Builder__copyRecord(iris_record *record) {
  iris_dup_object(&record->header);
  return record;
}

iris_record *Record_Builder__unsafeInsert(iris_string *name, iris_value value, iris_record *record) {
  return iris_record_set(iris_record_unique(record), string_label(name), iris_dup(value));
}

iris_record *Record_Builder__unsafeModify(iris_string *name, iris_object *function, iris_record *record) {
  uint32_t label = string_label(name);
  uint32_t slot = iris_record_slot(record, label);
  iris_value current = slot == UINT32_MAX ? IRIS_UNIT : iris_dup(record->values[slot]);
  iris_dup_object(function);
  iris_value value = iris_call_1(iris_from_object(function), current);
  return iris_record_set(iris_record_unique(record), label, value);
}

iris_record *Record_Builder__unsafeDelete(iris_string *name, iris_record *record) {
  return without_label(record, string_label(name));
}

iris_record *Record_Builder__unsafeRename(iris_string *from, iris_string *to, iris_record *record) {
  uint32_t from_label = string_label(from);
  uint32_t slot = iris_record_slot(record, from_label);
  iris_value value = slot == UINT32_MAX ? IRIS_UNIT : iris_dup(record->values[slot]);
  iris_record *removed = without_label(record, from_label);
  return iris_record_set(iris_record_unique(removed), string_label(to), value);
}
