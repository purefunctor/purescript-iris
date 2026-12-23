#include "iris.h"

bool Record_Unsafe__unsafeHas(iris_string *name, iris_record *record) {
  return iris_record_slot(record, iris_label_find(name)) != UINT32_MAX;
}

iris_value Record_Unsafe__unsafeGet(iris_string *name, iris_record *record) {
  uint32_t slot = iris_record_slot(record, iris_label_find(name));
  if (slot == UINT32_MAX) return IRIS_UNIT;
  return iris_dup(record->values[slot]);
}

iris_record *Record_Unsafe__unsafeSet(iris_string *name, iris_value value, iris_record *record) {
  uint32_t label = iris_label_intern(name);
  iris_record *result = iris_record_new(iris_shape_insert(record->shape, label));
  for (uint32_t index = 0, source = 0; index < result->shape->count; index++) {
    if (result->shape->labels[index] == label) {
      result->values[index] = iris_dup(value);
      if (source < record->shape->count && record->shape->labels[source] == label) source++;
    } else {
      result->values[index] = iris_dup(record->values[source++]);
    }
  }
  return result;
}

iris_record *Record_Unsafe__unsafeDelete(iris_string *name, iris_record *record) {
  uint32_t label = iris_label_find(name);
  iris_record *result = iris_record_new(iris_shape_remove(record->shape, label));
  for (uint32_t index = 0, source = 0; index < result->shape->count; index++, source++) {
    if (record->shape->labels[source] == label) source++;
    result->values[index] = iris_dup(record->values[source]);
  }
  return result;
}
