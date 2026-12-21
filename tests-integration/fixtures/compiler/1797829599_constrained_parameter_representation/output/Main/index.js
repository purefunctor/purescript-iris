import * as Data_Eq from "../Data.Eq/index.js";
export function compareWith(eqADict) {
  return (left) => (right) => /* @__PURE__ */ Data_Eq.eq(eqADict)(left)(right);
}
