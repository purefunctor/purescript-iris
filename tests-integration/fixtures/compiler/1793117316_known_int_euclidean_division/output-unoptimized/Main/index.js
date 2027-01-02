import * as $runtime from "../runtime.js";
import * as Data_EuclideanRing from "../Data.EuclideanRing/index.js";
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
export function leftAssociated(value) {
  return [
    (value - (2 | 0) | 0) - (3 | 0) | 0,
    /* @__PURE__ */ $runtime.intDiv(/* @__PURE__ */ $runtime.intDiv(value, 2 | 0), 3 | 0),
    /* @__PURE__ */ $runtime.intMod(/* @__PURE__ */ $runtime.intMod(value, 7 | 0), 3 | 0)
  ];
}
export const partiallyAppliedDivide = /* @__PURE__ */ Data_EuclideanRing.div(Data_EuclideanRing.euclideanRingInt)(100 | 0);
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
