export const K = "K";
export function num(dictionary) {
  return dictionary.num;
}
export function pick(dictionary) {
  return dictionary.pick;
}
export const numInt = { num: ($k) => 1 | 0 };
export const pickInt = { pick: (dictionary) => (dictionary$1) => (n) => ($k) => ($k$1) => (x) => [n, /* @__PURE__ */ x(dictionary)] };
export const test = /* @__PURE__ */ pick(pickInt)(numInt)(numInt)(5 | 0)("K")("K")((numIntDict) => /* @__PURE__ */ num(numIntDict)("K"));
