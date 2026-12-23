export const Proxy = "Proxy";
export const D = ($value0) => ({
  tag: "D",
  _1: $value0
});
export const Stop = "Stop";
export function c(dictionary) {
  return dictionary.c;
}
export function checked(cADict) {
  return (proxy) => {
    const $scrutinee = (/* @__PURE__ */ c(cADict)(proxy)).d;
    if ($scrutinee.tag === "D") {
      const { _1: constrained } = $scrutinee;
      const $scrutinee$1 = /* @__PURE__ */ constrained(cADict);
      const inner = $scrutinee$1;
      return inner;
    }
    if ($scrutinee === "Stop") {
      return "Stop";
    }
    throw new Error("Pattern match failure");
  };
}
export function inferred(cADict) {
  return (proxy) => (/* @__PURE__ */ c(cADict)(proxy)).n;
}
export const cFunctionTypeTypeArray = { c: ($proxy) => ({
  d: "Stop",
  n: "Stop"
}) };
export const useChecked = /* @__PURE__ */ checked(cFunctionTypeTypeArray)("Proxy");
export const useInferred = /* @__PURE__ */ inferred(cFunctionTypeTypeArray)("Proxy");
