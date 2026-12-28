import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Show from "../Data.Show/index.js";
import { showArrayImpl as Data_Show_showArrayImpl } from "../Data.Show/foreign.js";
export function open(showADict) {
  return (value) => {
    const show = Data_Show_showArrayImpl(/* @__PURE__ */ Data_Show.show(showADict));
    const $result = (other) => /* @__PURE__ */ show(other) + /* @__PURE__ */ show(other);
    return /* @__PURE__ */ $result([value]);
  };
}
export function superclass(ordADict) {
  return (left) => {
    return (right) => {
      const eqBDict = /* @__PURE__ */ ordADict.Eq0();
      const $result = (x) => (y) => /* @__PURE__ */ Data_Eq.eq(eqBDict)(x)(y);
      return /* @__PURE__ */ $result(left)(right);
    };
  };
}
