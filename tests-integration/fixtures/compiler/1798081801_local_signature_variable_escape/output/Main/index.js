import * as Data_Unit from "../Data.Unit/index.js";
import * as $foreign from "./foreign.js";
export function corrupt(cell) {
  const $value = {
    tag: "Just",
    _1: 1 | 0
  };
  return () => {
    cell.value = $value;
    return Data_Unit.unit;
  };
}
export function nested($a) {
  const record = { cell: newRef("Nothing") };
  return corrupt(record.cell);
}
export function validOuterVariable(value) {
  const cell = newRef("Nothing");
  return (($b) => {
    const $value = {
      tag: "Just",
      _1: value
    };
    return () => {
      cell.value = $value;
      return Data_Unit.unit;
    };
  })(Data_Unit.unit);
}
export const newRef = $foreign["newRef"];
export const statement = /* @__PURE__ */ (() => {
  return () => {
    const cell = { value: "Nothing" };
    return corrupt(cell)();
  };
})();
export const localName = /* @__PURE__ */ (() => {
  const cell = newRef("Nothing");
  return corrupt(cell);
})();
export const lambda = ((cell) => corrupt((($unit) => cell)(Data_Unit.unit)))(newRef("Nothing"));
export const recordPun = /* @__PURE__ */ (() => {
  const $scrutinee = { cell: newRef("Nothing") };
  const cell = $scrutinee.cell;
  return corrupt(cell);
})();
export const wildcardSignature = /* @__PURE__ */ (() => {
  const cell = newRef("Nothing");
  return corrupt(cell);
})();
export const annotatedValue = /* @__PURE__ */ (() => {
  const cell = newRef("Nothing");
  return corrupt(cell);
})();
