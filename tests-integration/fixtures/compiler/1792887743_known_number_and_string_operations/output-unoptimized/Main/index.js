import * as $runtime from "../runtime.js";
import * as Data_EuclideanRing from "../Data.EuclideanRing/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as $foreign from "./foreign.js";
export function numberAdd(left) {
  return (right) => {
    return left + right;
  };
}
export function numberSubtract(left) {
  return (right) => {
    return left - right;
  };
}
export function numberMultiply(left) {
  return (right) => {
    return left * right;
  };
}
export function numberDivide(left) {
  return (right) => {
    return left / right;
  };
}
export function numberSubtractGrouped(first) {
  return (second) => {
    return (third) => {
      return first - (second - third);
    };
  };
}
export function numberAddGrouped(first) {
  return (second) => {
    return (third) => {
      return first + (second + third);
    };
  };
}
export function stringAppend(left) {
  return (right) => {
    return left + right;
  };
}
export function stringAppendGrouped(first) {
  return (second) => {
    return (third) => {
      return first + (second + third);
    };
  };
}
export function numberAddOrder($boolean) {
  return observe("left")(20) + observe("right")(22);
}
export function integerDivide(left) {
  return (right) => {
    return /* @__PURE__ */ $runtime.intDiv(left, right);
  };
}
export function arrayAppend(left) {
  return (right) => {
    return [...left, ...right];
  };
}
export function genericAppend(semigroupValueDict) {
  return (left) => (right) => Data_Semigroup.append(semigroupValueDict)(left)(right);
}
export function integerBoundary(f) {
  return (f(1 | 0) + (2147483647 | 0) | 0) + ((2 | 0) + f(2 | 0) | 0) | 0;
}
export function separatedSum(f) {
  return (2147483647 | 0) + (f(7 | 0) + (f(3 | 0) + (2 | 0) | 0) | 0) | 0;
}
export function separatedProduct(f) {
  return /* @__PURE__ */ Math.imul(/* @__PURE__ */ Math.imul(/* @__PURE__ */ Math.imul(2147483647 | 0, f(7 | 0)), f(3 | 0)), 2147483647 | 0);
}
export function numberBoundary(x) {
  return x + 1 + 1;
}
export function stringBoundary(x) {
  return (y) => {
    return x + "a" + ("b" + y);
  };
}
export function stringFailure(x) {
  return (f) => {
    return x + "a" + ("b" + f(1 | 0));
  };
}
export const observe = $foreign["observe"];
export const readTrace = $foreign["readTrace"];
export const partiallyAppliedDivide = /* @__PURE__ */ Data_EuclideanRing.div(Data_EuclideanRing.euclideanRingNumber)(1);
export const partiallyAppliedAppend = /* @__PURE__ */ Data_Semigroup.append(Data_Semigroup.semigroupString)("prefix");
export const numberLiterals = [
  1.5 + 2,
  1.5 - 2,
  -1.5 * 0,
  1.5 / 2,
  1 / 0,
  0 / 0
];
export const numberComparisons = [
  1.25 < 1.5,
  1 === 1,
  -0 !== 0,
  .1 + .2 === .3
];
