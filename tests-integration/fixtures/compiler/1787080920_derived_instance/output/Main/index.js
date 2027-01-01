import * as $runtime from "../runtime.js";
import "../Data.Eq/index.js";
import "../Data.Show/index.js";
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
export const rendered = "42";
