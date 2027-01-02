import * as $runtime from "../runtime.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export const Identity = ($value0) => ({
  tag: "Identity",
  _1: $value0
});
export function eqIdentity(eqADict) {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "Identity" && right.tag === "Identity") {
        if (Data_Eq.eq(eqADict)(left._1)(right._1)) {
          return true;
        } else {
          return false;
        }
      }
      throw $runtime.patternFailure();
    };
  } };
}
export function ordIdentity(ordADict) {
  return {
    Eq0: () => eqIdentity(ordADict.Eq0()),
    compare: (left) => {
      return (right) => {
        if (left.tag === "Identity" && right.tag === "Identity") {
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
export const eq1Identity = { eq1: (eqADict) => Data_Eq.eq(eqIdentity(eqADict)) };
export const ord1Identity = {
  Eq10: () => eq1Identity,
  compare1: (ordADict) => Data_Ord.compare(ordIdentity(ordADict))
};
