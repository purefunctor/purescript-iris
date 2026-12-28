import * as $runtime from "../runtime.js";
export const Unit = "Unit";
export const eqUnit = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left === "Unit" && right === "Unit") {
        return true;
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const ordUnit = /* @__PURE__ */ (() => {
  return {
    Eq0: () => eqUnit,
    compare: (left) => {
      return (right) => {
        if (left === "Unit" && right === "Unit") {
          return "EQ";
        }
        throw $runtime.patternFailure();
      };
    }
  };
})();
