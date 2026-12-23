export const K = "K";
export function num(dictionary) {
  return dictionary.num;
}
export function need(dictionary) {
  return ($k) => (x) => /* @__PURE__ */ x(dictionary);
}
export function useSynonym(dictionary) {
  return (k) => (x) => /* @__PURE__ */ need(dictionary)(k)((dictionary$1) => /* @__PURE__ */ x(dictionary$1));
}
export const numInt = { num: ($k) => 1 | 0 };
export const test = /* @__PURE__ */ useSynonym(numInt)("K")((numIntDict) => /* @__PURE__ */ num(numIntDict)("K"));
