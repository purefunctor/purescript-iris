import * as $runtime from "../runtime.js";
import "../Data.EuclideanRing/index.js";
export function integerDivide(left) {
  return (right) => {
    return /* @__PURE__ */ $runtime.intDiv(left, right);
  };
}
export function integerModulo(left) {
  return (right) => {
    return /* @__PURE__ */ $runtime.intMod(left, right);
  };
}
export function halveAndRemainder(value) {
  return /* @__PURE__ */ $runtime.intDiv(value, 2 | 0) + /* @__PURE__ */ $runtime.intMod(value, 2 | 0) | 0;
}
export function partiallyAppliedDivide(right) {
  return /* @__PURE__ */ $runtime.intDiv(100 | 0, right);
}
export const quotients = [
  /* @__PURE__ */ $runtime.intDiv(-7 | 0, 2 | 0),
  /* @__PURE__ */ $runtime.intDiv(-7 | 0, -2 | 0),
  /* @__PURE__ */ $runtime.intDiv(-2147483648 | 0, -1 | 0),
  /* @__PURE__ */ $runtime.intDiv(7 | 0, 0 | 0)
];
export const remainders = [
  /* @__PURE__ */ $runtime.intMod(-7 | 0, -2 | 0),
  /* @__PURE__ */ $runtime.intMod(-1 | 0, -2147483648 | 0),
  /* @__PURE__ */ $runtime.intMod(-2147483648 | 0, -1 | 0),
  /* @__PURE__ */ $runtime.intMod(7 | 0, 0 | 0)
];
