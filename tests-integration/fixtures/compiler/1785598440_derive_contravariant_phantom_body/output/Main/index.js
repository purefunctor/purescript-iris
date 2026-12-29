import * as $runtime from "../runtime.js";
export const Constant = ($value0) => ({
  tag: "Constant",
  _1: $value0
});
export const contravariantConstantType = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "Constant") {
        return {
          tag: "Constant",
          _1: value._1
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
