import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Show from "../Data.Show/index.js";
export function open(showADict) {
  return (value) => {
    const showBDict = /* @__PURE__ */ Data_Show.showArray(showADict);
    const $result = (other) => /* @__PURE__ */ Data_Show.show(showBDict)(other) + /* @__PURE__ */ Data_Show.show(showBDict)(other);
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
