import * as Data_Function from "../Data.Function/index.js";
import * as $runtime from "../runtime.js";
export const Self = "Self";
export const Element = "Element";
export function walk(dictionary) {
  return dictionary.walk;
}
export function walkArray(walkADict) {
  return { walk: ($array) => 1 | 0 };
}
const $lazy_walkSelf = $runtime.binding("walkSelf", () => {
  return { walk: /* @__PURE__ */ walk($lazy_walkSelf()) };
});
const $lazy_walkWrapped = $runtime.binding("walkWrapped", () => {
  return $lazy_walkWrapped();
});
const $lazy_walkElement = $runtime.binding("walkElement", () => {
  return { walk: Data_Function.const(($element) => 1 | 0)(/* @__PURE__ */ walk(/* @__PURE__ */ walkArray($lazy_walkElement()))(["Element"])) };
});
export const walkSelf = $lazy_walkSelf();
export const walkWrapped = $lazy_walkWrapped();
export const walkElement = $lazy_walkElement();
