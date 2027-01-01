import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import "../Lookalike/index.js";
export function partiallyAppliedEqual(right) {
  return (1 | 0) === right;
}
export function partiallyAppliedLessThan(right) {
  return (1 | 0) < right;
}
export function genericEqual(eqValueDict) {
  return (left) => (right) => Data_Eq.eq(eqValueDict)(left)(right);
}
export function genericLessThan(ordValueDict) {
  return (left) => (right) => Data_Ord.lessThan(ordValueDict)(left)(right);
}
export function unitEqual(left) {
  return (right) => {
    return true;
  };
}
export function wrappedEqual(left) {
  return (right) => {
    return true;
  };
}
export function wrappedGreaterThan(left) {
  return (right) => {
    return true;
  };
}
export function lookalikeLessThan(left) {
  return (right) => {
    return false;
  };
}
