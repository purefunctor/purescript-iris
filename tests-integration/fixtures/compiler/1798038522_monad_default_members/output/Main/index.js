import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Monad from "../Control.Monad/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as $runtime from "../runtime.js";
export function unbox(value) {
  return value;
}
const $lazy_functorBox = $runtime.binding("functorBox", () => {
  return { map: /* @__PURE__ */ Control_Applicative.liftA1($lazy_applicativeBox()) };
});
const $lazy_applyBox = $runtime.binding("applyBox", () => {
  return {
    Functor0: () => $lazy_functorBox(),
    apply: /* @__PURE__ */ Control_Monad.ap($lazy_monadBox())
  };
});
const $lazy_applicativeBox = $runtime.binding("applicativeBox", () => {
  return {
    Apply0: () => $lazy_applyBox(),
    pure: (value) => value
  };
});
const $lazy_bindBox = $runtime.binding("bindBox", () => {
  return {
    Apply0: () => $lazy_applyBox(),
    bind: (value) => (next) => next(value)
  };
});
const $lazy_monadBox = $runtime.binding("monadBox", () => {
  return {
    Applicative0: () => $lazy_applicativeBox(),
    Bind1: () => $lazy_bindBox()
  };
});
export const functorBox = $lazy_functorBox();
export const applyBox = $lazy_applyBox();
export const applicativeBox = $lazy_applicativeBox();
export const bindBox = $lazy_bindBox();
export const monadBox = $lazy_monadBox();
export const mapped = unbox(/* @__PURE__ */ Data_Functor.map($lazy_functorBox())((section90) => section90 + (1 | 0) | 0)(1 | 0));
