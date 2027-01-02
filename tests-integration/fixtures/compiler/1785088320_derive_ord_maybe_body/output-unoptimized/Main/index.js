import * as $runtime from "../runtime.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export const Nothing = "Nothing";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export function eqMaybe(eqADict) {
  return { eq: (left) => {
    return (right) => {
      if (left === "Nothing" && right === "Nothing") {
        return true;
      }
      if (left.tag === "Just" && right.tag === "Just") {
        if (Data_Eq.eq(eqADict)(left._1)(right._1)) {
          return true;
        } else {
          return false;
        }
      }
      return false;
    };
  } };
}
export function ordMaybe(ordADict) {
  return {
    Eq0: () => eqMaybe(ordADict.Eq0()),
    compare: (left) => {
      return (right) => {
        if (left === "Nothing" && right === "Nothing") {
          return "EQ";
        }
        if (left === "Nothing") {
          return "LT";
        }
        if (right === "Nothing") {
          return "GT";
        }
        if (left.tag === "Just" && right.tag === "Just") {
          const $scrutinee = Data_Ord.compare(ordADict)(left._1)(right._1);
          if ($scrutinee === "EQ") {
            return "EQ";
          }
          const ordering = $scrutinee;
          return ordering;
        }
        throw $runtime.patternFailure();
      };
    }
  };
}
