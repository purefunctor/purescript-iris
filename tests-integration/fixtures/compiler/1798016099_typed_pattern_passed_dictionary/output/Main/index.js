import * as Data_Show from "../Data.Show/index.js";
export function equation($function) {
  return /* @__PURE__ */ $function(Data_Show.showInt)(1 | 0) + /* @__PURE__ */ $function(Data_Show.showBoolean)(true);
}
export const letPattern = /* @__PURE__ */ (() => {
  const $function = Data_Show.show;
  return /* @__PURE__ */ $function(Data_Show.showInt)(1 | 0) + /* @__PURE__ */ $function(Data_Show.showBoolean)(true);
})();
export const casePattern = /* @__PURE__ */ (() => {
  const $function = Data_Show.show;
  return /* @__PURE__ */ $function(Data_Show.showInt)(1 | 0) + /* @__PURE__ */ $function(Data_Show.showBoolean)(true);
})();
export const guardPattern = (() => {
  const $function = Data_Show.show;
  return /* @__PURE__ */ $function(Data_Show.showInt)(1 | 0) + /* @__PURE__ */ $function(Data_Show.showBoolean)(true);
  throw new Error("Pattern match failure");
})();
