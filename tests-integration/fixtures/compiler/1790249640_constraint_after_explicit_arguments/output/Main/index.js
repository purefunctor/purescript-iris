import * as $runtime from "../runtime.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import "../Data.Lens.Iso/index.js";
import "../Data.Profunctor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function partial(composeArgument) {
  return /* @__PURE__ */ Math.imul(composeArgument + (8 | 0) | 0, 2 | 0);
}
export function after(prefix) {
  return (showADict) => (value) => prefix + Data_Show.show(showADict)(value);
}
export function before(showADict) {
  return (prefix) => (value) => prefix + Data_Show.show(showADict)(value);
}
export function applied(value) {
  return "partial=" + Data_Show_showIntImpl(value);
}
export function branches($boolean) {
  return (showADict) => {
    return ($a) => {
      if ($boolean === true) {
        return "true=" + Data_Show.show(showADict)($a);
      }
      if ($boolean === false) {
        return "false=" + Data_Show.show(showADict)($a);
      }
      throw $runtime.patternFailure();
    };
  };
}
export function interleaved(showADict) {
  return (value) => (eqBDict) => (left) => (right) => Data_Eq.eq(eqBDict)(left)(right) ? Data_Show.show(showADict)(value) : "different";
}
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
export const test = 42 | 0;
export const direct = "value=42";
export const dictionaryFirst = "before=17";
export const eta = after;
export const local = "local=13";
