import "../Record.Builder/index.js";
import { copyRecord as Record_Builder_copyRecord, unsafeDelete as Record_Builder_unsafeDelete } from "../Record.Builder/foreign.js";
export function withZ(value) {
  return (point) => {
    return {
      ...point,
      z: value
    };
  };
}
export function shifted(point) {
  return {
    ...point,
    x: point.x + (1 | 0) | 0,
    y: /* @__PURE__ */ Math.imul(point.y, 2 | 0)
  };
}
export function insertedThenModified(point) {
  return {
    ...point,
    z: 6 | 0
  };
}
export function mergedOnto(point) {
  return {
    ...point,
    y: 20 | 0,
    z: 30 | 0
  };
}
export function withoutY(point) {
  const r2 = Record_Builder_copyRecord(point);
  return Record_Builder_unsafeDelete("y")(r2);
}
export function unknownBuilder(builder) {
  return (point) => {
    return builder(Record_Builder_copyRecord(point));
  };
}
