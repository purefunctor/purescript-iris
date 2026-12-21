#include "iris.h"

#include <stdlib.h>

static uint32_t string_label(iris_string *name) {
  size_t length;
  char *bytes = iris_string_to_utf8(name, &length);
  uint32_t label = iris_label(bytes);
  free(bytes);
  return label;
}

static iris_record *with_labels(const uint32_t labels[], uint32_t count) {
  return iris_record_new(iris_shape_intern(count, labels));
}

bool Record_Unsafe__unsafeHas(iris_string *name, iris_record *record) {
  return iris_record_slot(record, string_label(name)) != UINT32_MAX;
}

iris_value Record_Unsafe__unsafeGet(iris_string *name, iris_record *record) {
  uint32_t slot = iris_record_slot(record, string_label(name));
  if (slot == UINT32_MAX) return IRIS_UNIT;
  return iris_dup(record->values[slot]);
}

iris_record *Record_Unsafe__unsafeSet(iris_string *name, iris_value value, iris_record *record) {
  uint32_t label = string_label(name);
  uint32_t count = record->shape->count;
  uint32_t *labels = malloc(sizeof(uint32_t) * (count + 1));
  if (labels == NULL) iris_fail("out of memory");

  uint32_t total = 0;
  bool placed = false;
  for (uint32_t index = 0; index < count; index++) {
    uint32_t existing = record->shape->labels[index];
    if (!placed && label <= existing) {
      labels[total++] = label;
      placed = true;
      if (label == existing) continue;
    }
    labels[total++] = existing;
  }
  if (!placed) labels[total++] = label;

  iris_record *result = with_labels(labels, total);
  free(labels);
  for (uint32_t index = 0; index < total; index++) {
    uint32_t current = result->shape->labels[index];
    if (current == label) {
      result->values[index] = iris_dup(value);
    } else {
      result->values[index] = iris_dup(record->values[iris_record_slot(record, current)]);
    }
  }
  return result;
}

iris_record *Record_Unsafe__unsafeDelete(iris_string *name, iris_record *record) {
  uint32_t label = string_label(name);
  uint32_t count = record->shape->count;
  uint32_t *labels = malloc(sizeof(uint32_t) * (count + 1));
  if (labels == NULL) iris_fail("out of memory");

  uint32_t total = 0;
  for (uint32_t index = 0; index < count; index++) {
    if (record->shape->labels[index] != label) labels[total++] = record->shape->labels[index];
  }

  iris_record *result = with_labels(labels, total);
  free(labels);
  for (uint32_t index = 0; index < total; index++) {
    uint32_t slot = iris_record_slot(record, result->shape->labels[index]);
    result->values[index] = iris_dup(record->values[slot]);
  }
  return result;
}
