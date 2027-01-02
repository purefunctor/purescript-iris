import * as $runtime from "../runtime.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Lens_Iso from "../Data.Lens.Iso/index.js";
import * as Data_Profunctor from "../Data.Profunctor/index.js";
import * as Data_Show from "../Data.Show/index.js";
export function after(prefix) {
  return (showADict) => (value) => prefix + Data_Show.show(showADict)(value);
}
export function before(showADict) {
  return (prefix) => (value) => prefix + Data_Show.show(showADict)(value);
}
export function branches($boolean) {
  return (showADict) => {
    return ($a) => {
      if ($boolean === true) {
        const value = $a;
        return "true=" + Data_Show.show(showADict)(value);
      }
      if ($boolean === false) {
        const value$1 = $a;
        return after("false=")(showADict)(value$1);
      }
      throw $runtime.patternFailure();
    };
  };
}
export function interleaved(showADict) {
  return (value) => (eqBDict) => (left) => (right) => Data_Eq.eq(eqBDict)(left)(right) ? Data_Show.show(showADict)(value) : "different";
}
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
export const test = Data_Lens_Iso.iso(categoryFunctionDictIdentity)(categoryFunctionDictIdentity)(Data_Profunctor.profunctorFn)(categoryFunctionDictIdentity)(42 | 0);
export const partial = Data_Lens_Iso.iso((section46) => section46 + (3 | 0) | 0)((section53) => /* @__PURE__ */ Math.imul(section53, 2 | 0))(Data_Profunctor.profunctorFn)((section60) => section60 + (5 | 0) | 0);
export const direct = after("value=")(Data_Show.showInt)(42 | 0);
export const applied = /* @__PURE__ */ after("partial=")(Data_Show.showInt);
export const dictionaryFirst = before(Data_Show.showInt)("before=")(17 | 0);
export const eta = after;
export const local = (() => {
  const nested = (prefix) => {
    return (showADict) => (value) => prefix + Data_Show.show(showADict)(value);
  };
  return nested("local=")(Data_Show.showInt)(13 | 0);
})();
