import * as $runtime from "../runtime.js";
export const Item = "Item";
export const Other = "Other";
function $const(a) {
  return ($b) => {
    return a;
  };
}
export function size(dictionary) {
  return dictionary.size;
}
export function walk(dictionary) {
  return dictionary.walk;
}
const $lazy_walkItem = $runtime.binding("walkItem", () => {
  return {
    Size0: () => sizeItem,
    walk: $const(($item) => 1 | 0)(/* @__PURE__ */ walk($lazy_walkOther())("Other"))
  };
});
const $lazy_walkOther = $runtime.binding("walkOther", () => {
  return {
    Size0: () => sizeOther,
    walk: $const(($other) => 1 | 0)(/* @__PURE__ */ size(/* @__PURE__ */ $lazy_walkItem().Size0())("Item"))
  };
});
export const sizeItem = { size: ($item) => 1 | 0 };
export const sizeOther = { size: ($other) => 1 | 0 };
export const walkItem = $lazy_walkItem();
export const walkOther = $lazy_walkOther();
export { $const as "const" };
