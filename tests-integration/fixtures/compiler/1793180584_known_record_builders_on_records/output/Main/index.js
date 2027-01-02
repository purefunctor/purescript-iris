import * as Control_Semigroupoid from "../Control.Semigroupoid/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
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
        return Record_Builder.build($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_1("Proxy")(decode))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_2("Proxy")(decode))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_3("Proxy")(decode))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_1("Proxy")(transform))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_2("Proxy")(transform))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_3("Proxy")(transform))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_1("Proxy")(encode))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_2("Proxy")(encode))($specialized_Record_Builder_modify_3("Proxy")(encode))))))))))(color);
      };
    };
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
const $specialized_Control_Semigroupoid_composeFlipped_0 = /* @__PURE__ */ Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder);
const $specialized_Record_Builder_modify_1 = /* @__PURE__ */ Record_Builder.modify({})({})(/* @__PURE__ */ $symbol("red"));
const $specialized_Record_Builder_modify_2 = /* @__PURE__ */ Record_Builder.modify({})({})(/* @__PURE__ */ $symbol("green"));
const $specialized_Record_Builder_modify_3 = /* @__PURE__ */ Record_Builder.modify({})({})(/* @__PURE__ */ $symbol("blue"));
