export const Item = "Item";
export function other(dictionary) {
  return dictionary.other;
}
export function poly(dictionary) {
  return dictionary.poly;
}
export const otherInt = { other: ($int) => 1 | 0 };
export const polyItem = { poly: (otherBDict) => ($item) => ($b) => 1 | 0 };
export const result = /* @__PURE__ */ poly(polyItem)(otherInt)("Item")(1 | 0);
