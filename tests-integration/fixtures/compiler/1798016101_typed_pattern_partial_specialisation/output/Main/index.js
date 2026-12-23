import * as Data_Show from "../Data.Show/index.js";
export function showFirst(showADict) {
  return (value) => ($b) => /* @__PURE__ */ Data_Show.show(showADict)(value);
}
export function keep(value) {
  return value;
}
export const synonym = /* @__PURE__ */ (() => {
  const $scrutinee = /* @__PURE__ */ showFirst(Data_Show.showInt);
  const $function = $scrutinee;
  return $function(1 | 0)(true) + $function(2 | 0)("text");
})();
export const literal = /* @__PURE__ */ (() => {
  const $scrutinee = /* @__PURE__ */ showFirst(Data_Show.showInt);
  const $function = $scrutinee;
  return $function(1 | 0)(true) + $function(2 | 0)("text");
})();
export const parameterised = /* @__PURE__ */ (() => {
  const $function = keep;
  return $function([1 | 0]);
})();
