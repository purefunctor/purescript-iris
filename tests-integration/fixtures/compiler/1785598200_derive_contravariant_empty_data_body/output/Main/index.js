import * as $runtime from "../runtime.js";
export const contravariantEmptyType = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      throw $runtime.patternFailure();
    };
  } };
})();
