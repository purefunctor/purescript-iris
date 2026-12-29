import * as Data_Ord from "../Data.Ord/index.js";
import * as Keys from "../Keys/index.js";
export function after(left) {
  return (right) => {
    return /* @__PURE__ */ Data_Ord.greaterThan(Keys.ordKey)(left)(right);
  };
}
export function before(left) {
  return (right) => {
    return /* @__PURE__ */ Data_Ord.lessThan(Keys.ordFlag)(left)(right);
  };
}
export function earlier(left) {
  return (right) => {
    return /* @__PURE__ */ Data_Ord.min(Keys.ordKey)(left)(right);
  };
}
export function afterDescending(left) {
  return (right) => {
    return /* @__PURE__ */ Data_Ord.greaterThan(Keys.ordReverseKey)(left)(right);
  };
}
export function afterFlag(left) {
  return (right) => {
    return /* @__PURE__ */ Data_Ord.greaterThan(Keys.ordNestedFlag)(left)(right);
  };
}
export function afterReverse(left) {
  return (right) => {
    return /* @__PURE__ */ Data_Ord.greaterThan(Keys.ordNestedReverse)(left)(right);
  };
}
