import * as Data_Function from "../Data.Function/index.js";
import * as $runtime from "../runtime.js";
export const Item = "Item";
export function increment(n) {
  return n + (1 | 0) | 0;
}
export function ignore($function) {
  return increment;
}
export function walk(dictionary) {
  return dictionary.walk;
}
const $lazy_walkItem = $runtime.binding("walkItem", () => {
  return { walk: Data_Function.const(ignore((showADict) => Data_Function.const(Data_Function.const(/* @__PURE__ */ walk($lazy_walkItem())("Item"))(Data_Function.const(increment))))) };
});
export const walkItem = $lazy_walkItem();
export const walked = /* @__PURE__ */ walk($lazy_walkItem())("Item")(1 | 0);
