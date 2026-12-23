import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export const Dict = ($value0) => ({
  tag: "Dict",
  _1: $value0
});
export const Field = ($value0) => ({
  tag: "Field",
  _1: $value0
});
export const Tagged = ($value0) => ({
  tag: "Tagged",
  _1: $value0
});
export function eqDict(dictionary) {
  return { eq: ($dict) => {
    if ($dict.tag === "Dict") {
      const { _1: a } = $dict;
      return ($dict$1) => {
        if ($dict$1.tag === "Dict") {
          const { _1: b } = $dict$1;
          return a === b;
        } else {
          throw new Error("Pattern match failure");
        }
      };
    } else {
      throw new Error("Pattern match failure");
    }
  } };
}
export function eqTagged(dictionary) {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "Tagged" && right.tag === "Tagged") {
        const { _1: left0 } = left;
        const { _1: right0 } = right;
        if (left0 === right0) {
          return true;
        } else {
          return false;
        }
      }
      throw new Error("Pattern match failure");
    };
  } };
}
export const eqField = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "Field" && right.tag === "Field") {
        const { _1: left0 } = left;
        const { _1: right0 } = right;
        if (/* @__PURE__ */ Data_Eq.eq(eqDict)(left0)(right0)) {
          return true;
        } else {
          return false;
        }
      }
      throw new Error("Pattern match failure");
    };
  } };
})();
export const eqWrap = eqDict;
export const ordTagged = /* @__PURE__ */ (() => {
  return {
    Eq0: () => eqTagged,
    compare: (left) => {
      return (right) => {
        if (left.tag === "Tagged" && right.tag === "Tagged") {
          const { _1: left0 } = left;
          const { _1: right0 } = right;
          const $scrutinee = /* @__PURE__ */ Data_Ord.compare(Data_Ord.ordInt)(left0)(right0);
          if ($scrutinee === "EQ") {
            return "EQ";
          }
          const ordering = $scrutinee;
          return ordering;
        }
        throw new Error("Pattern match failure");
      };
    }
  };
})();
