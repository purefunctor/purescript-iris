export const Item = "Item";
export function size(dictionary) {
  return dictionary.size;
}
export const sizeItem = { size: ($item) => 1 | 0 };
export const result = /* @__PURE__ */ size(sizeItem)("Item");
