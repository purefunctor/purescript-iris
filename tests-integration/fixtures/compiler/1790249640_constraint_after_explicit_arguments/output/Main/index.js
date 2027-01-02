import * as $runtime from "../runtime.js";
import * as Control_Category from "../Control.Category/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function partial(composeArgument) {
  return /* @__PURE__ */ Math.imul(composeArgument + (8 | 0) | 0, 2 | 0);
}
export function after(prefix) {
  return (showADict) => (value) => prefix + showADict.show(value);
}
export function before(showADict) {
  return (prefix) => (value) => prefix + showADict.show(value);
}
export function applied(value) {
  return "partial=" + Data_Show_showIntImpl(value);
}
export function branches($boolean) {
  return (showADict) => {
    return ($a) => {
      if ($boolean === true) {
        return "true=" + showADict.show($a);
      }
      if ($boolean === false) {
        return "false=" + showADict.show($a);
      }
      throw $runtime.patternFailure();
    };
  };
}
export function interleaved(showADict) {
  return (value) => (eqBDict) => (left) => (right) => eqBDict.eq(left)(right) ? showADict.show(value) : "different";
}
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
export const test = 42 | 0;
export const direct = "value=42";
export const dictionaryFirst = "before=17";
export const eta = after;
export const local = "local=13";
