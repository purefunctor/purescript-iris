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
export function leftAssociated(value) {
  return [
    (value - (2 | 0) | 0) - (3 | 0) | 0,
    /* @__PURE__ */ $runtime.intDiv(/* @__PURE__ */ $runtime.intDiv(value, 2 | 0), 3 | 0),
    /* @__PURE__ */ $runtime.intMod(/* @__PURE__ */ $runtime.intMod(value, 7 | 0), 3 | 0)
  ];
}
export const quotients = [
  -4 | 0,
  4 | 0,
  -2147483648 | 0,
  0 | 0
];
export const remainders = [
  1 | 0,
  2147483647 | 0,
  0 | 0,
  0 | 0
];
