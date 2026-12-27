import "../Data.Eq/index.js";
import "../Data.Show/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $runtime from "../runtime.js";
export const Box = "Box";
export function showIdentity(showADict) {
  return showADict;
}
export const eqBox = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left === "Box" && right === "Box") {
        return true;
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const equal = true;
export const rendered = /* @__PURE__ */ Data_Show_showIntImpl(42 | 0);
