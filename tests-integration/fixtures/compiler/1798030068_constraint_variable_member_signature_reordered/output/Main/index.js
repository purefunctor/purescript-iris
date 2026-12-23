export const K = "K";
export function num(dictionary) {
  return dictionary.num;
}
export function pick(dictionary) {
  return dictionary.pick;
}
export const numInt = { num: ($k) => 1 | 0 };
export const numString = { num: ($k) => 2 | 0 };
export const pickInt = { pick: (dictionary) => (dictionary$1) => ($int) => ($k) => ($k$1) => (x) => (y) => [/* @__PURE__ */ x(dictionary), /* @__PURE__ */ y(dictionary$1)] };
export const test = /* @__PURE__ */ pick(pickInt)(numInt)(numString)(0 | 0)("K")("K")((numIntDict) => /* @__PURE__ */ num(numIntDict)("K"))((numStringDict) => /* @__PURE__ */ num(numStringDict)("K"));
