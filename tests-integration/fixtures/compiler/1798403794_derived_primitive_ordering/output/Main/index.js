import * as Data_Ord from "../Data.Ord/index.js";
import * as Keys from "../Keys/index.js";
export function after(left) {
  return (right) => {
    return left > right;
  };
}
export function before(left) {
  return (right) => {
    return left < right;
  };
}
export function earlier(left) {
  return (right) => {
    if (left <= right) {
      return left;
    } else {
      return right;
    }
  };
}
export function afterDescending(left) {
  return (right) => {
    return /* @__PURE__ */ Data_Ord.greaterThan(Keys.ordReverseKey)(left)(right);
  };
}
export function afterFlag(left) {
  return (right) => {
    return left > right;
  };
}
export function afterReverse(left) {
  return (right) => {
    return /* @__PURE__ */ Data_Ord.greaterThan(Keys.ordNestedReverse)(left)(right);
  };
}
