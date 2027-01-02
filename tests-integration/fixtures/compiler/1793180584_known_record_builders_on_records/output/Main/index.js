import "../Control.Semigroupoid/index.js";
import "../Record.Builder/index.js";
import * as Record_Unsafe_Union from "../Record.Unsafe.Union/index.js";
import { copyRecord as Record_Builder_copyRecord, unsafeDelete as Record_Builder_unsafeDelete } from "../Record.Builder/foreign.js";
export function withZ(value) {
  return (point) => {
    const record = Record_Builder_copyRecord(point);
    record.z = value;
    return record;
  };
}
export function shifted(point) {
  const record = Record_Builder_copyRecord(point);
  record.x = record.x + (1 | 0) | 0;
  record.y = /* @__PURE__ */ Math.imul(record.y, 2 | 0);
  return record;
}
export function insertedThenModified(point) {
  const record = Record_Builder_copyRecord(point);
  record.z = 5 | 0;
  record.z = record.z + (1 | 0) | 0;
  return record;
}
export function mergedOnto(point) {
  const r2 = Record_Builder_copyRecord(point);
  return Record_Unsafe_Union.unsafeUnionFn({
    y: 20 | 0,
    z: 30 | 0
  }, r2);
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
export function adjust(decode) {
  return (transform) => {
    return (encode) => {
      return (color) => {
        const record = Record_Builder_copyRecord(color);
        record.red = decode(record.red);
        record.green = decode(record.green);
        record.blue = decode(record.blue);
        record.red = transform(record.red);
        record.green = transform(record.green);
        record.blue = transform(record.blue);
        record.red = encode(record.red);
        record.green = encode(record.green);
        record.blue = encode(record.blue);
        return record;
      };
    };
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
