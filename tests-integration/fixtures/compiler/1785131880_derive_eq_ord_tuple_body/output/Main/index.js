import * as $runtime from "../runtime.js";
export const Tuple = ($value0) => ($value1) => ({
  tag: "Tuple",
  _1: $value0,
  _2: $value1
});
export function eqTuple(eqADict) {
  return (eqBDict) => {
    return { eq: (left) => {
      return (right) => {
        if (left.tag === "Tuple" && right.tag === "Tuple") {
          if (eqADict.eq(left._1)(right._1)) {
            return eqBDict.eq(left._2)(right._2);
          } else {
            return false;
          }
        }
        throw $runtime.patternFailure();
      };
    } };
  };
}
export function ordTuple(ordADict) {
  return (ordBDict) => {
    return {
      Eq0: () => eqTuple(ordADict.Eq0())(ordBDict.Eq0()),
      compare: (left) => {
        return (right) => {
          if (left.tag === "Tuple" && right.tag === "Tuple") {
            const $scrutinee = ordADict.compare(left._1)(right._1);
            if ($scrutinee === "EQ") {
              return ordBDict.compare(left._2)(right._2);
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
