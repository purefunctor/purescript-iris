import * as Data_Show from "../Data.Show/index.js";
export function identity(value) {
  return value;
}
export const casePattern = /* @__PURE__ */ (() => {
  const $function = identity;
  return /* @__PURE__ */ Data_Show.show(Data_Show.showInt)($function(1 | 0)) + $function("text");
})();
export const guardPattern = (() => {
  const $function = Data_Show.show;
  return /* @__PURE__ */ $function(Data_Show.showInt)(1 | 0) + /* @__PURE__ */ $function(Data_Show.showBoolean)(true);
  throw new Error("Pattern match failure");
})();
