import * as Data_Eq from "../Data.Eq/index.js";
export const Tagged = ($value0) => ({
  tag: "Tagged",
  _1: $value0
});
export function eqTagged(eqADict) {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "Tagged" && right.tag === "Tagged") {
        const { _1: left0 } = left;
        const { _1: right0 } = right;
        if (/* @__PURE__ */ Data_Eq.eq(eqADict)(left0)(right0)) {
          return true;
        } else {
          return false;
        }
      }
      throw new Error("Pattern match failure");
    };
  } };
}
export const genericTaggedConstructorArgument = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      const field0 = representation;
      return {
        tag: "Tagged",
        _1: field0
      };
    },
    from: (value) => {
      if (value.tag === "Tagged") {
        const { _1: field0$1 } = value;
        return field0$1;
      }
      throw new Error("Pattern match failure");
    }
  };
})();
