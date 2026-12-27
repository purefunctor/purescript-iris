import * as Control_Category from "../Control.Category/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Show from "../Data.Show/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $runtime from "../runtime.js";
export function partial(composeArgument) {
  const composeArgument$1 = composeArgument + (3 | 0) | 0;
  return (composeArgument$1 + (5 | 0) | 0) * (2 | 0) | 0;
}
export function after(prefix) {
  return (showADict) => (value) => prefix + /* @__PURE__ */ Data_Show.show(showADict)(value);
}
export function before(showADict) {
  return (prefix) => (value) => prefix + /* @__PURE__ */ Data_Show.show(showADict)(value);
}
export function branches($boolean) {
  return (showADict) => {
    return ($a) => {
      if ($boolean === true) {
        const value = $a;
        return "true=" + /* @__PURE__ */ Data_Show.show(showADict)(value);
      }
      if ($boolean === false) {
        const value$1 = $a;
        return "false=" + /* @__PURE__ */ Data_Show.show(showADict)(value$1);
      }
      $runtime.fail();
    };
  };
}
export function interleaved(showADict) {
  return (value) => (eqBDict) => (left) => (right) => /* @__PURE__ */ Data_Eq.eq(eqBDict)(left)(right) ? /* @__PURE__ */ Data_Show.show(showADict)(value) : "different";
}
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
export const test = /* @__PURE__ */ (() => {
  const composeArgument = /* @__PURE__ */ categoryFunctionDictIdentity(42 | 0);
  return /* @__PURE__ */ categoryFunctionDictIdentity(/* @__PURE__ */ categoryFunctionDictIdentity(composeArgument));
})();
export const direct = "value=" + /* @__PURE__ */ Data_Show_showIntImpl(42 | 0);
export const applied = /* @__PURE__ */ after("partial=")(Data_Show.showInt);
export const dictionaryFirst = "before=" + /* @__PURE__ */ Data_Show_showIntImpl(17 | 0);
export const eta = after;
export const local = "local=" + /* @__PURE__ */ Data_Show_showIntImpl(13 | 0);
