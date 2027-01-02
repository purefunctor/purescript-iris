import * as $runtime from "../runtime.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export const Wrap = ($value0) => ({
  tag: "Wrap",
  _1: $value0
});
export function eqWrapType(eq1FDict) {
  return (eqADict) => {
    return { eq: (left) => {
      return (right) => {
        if (left.tag === "Wrap" && right.tag === "Wrap") {
          if (Data_Eq.eq1(eq1FDict)(eqADict)(left._1)(right._1)) {
            return true;
          } else {
            return false;
          }
        }
        throw $runtime.patternFailure();
      };
    } };
  };
}
export function eq1WrapType(eq1FDict) {
  return { eq1: (eqADict) => Data_Eq.eq(eqWrapType(eq1FDict)(eqADict)) };
}
export function ordWrapType(ord1FDict) {
  return (ordADict) => {
    return {
      Eq0: () => eqWrapType(ord1FDict.Eq10())(ordADict.Eq0()),
      compare: (left) => {
        return (right) => {
          if (left.tag === "Wrap" && right.tag === "Wrap") {
            const $scrutinee = Data_Ord.compare1(ord1FDict)(ordADict)(left._1)(right._1);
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
  };
}
export function ord1WrapType(ord1FDict) {
  return {
    Eq10: () => eq1WrapType(ord1FDict.Eq10()),
    compare1: (ordADict) => Data_Ord.compare(ordWrapType(ord1FDict)(ordADict))
  };
}
