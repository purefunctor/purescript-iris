export const Proxy = "Proxy";
export const D = "D";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function c(dictionary) {
  return dictionary.c;
}
export function test(value) {
  return /* @__PURE__ */ c(cALabelled)(value);
}
export const cALabelled = { c: ($a) => 0 | 0 };
export const cPairARowALabelled = { c: ($pair) => 1 | 0 };
