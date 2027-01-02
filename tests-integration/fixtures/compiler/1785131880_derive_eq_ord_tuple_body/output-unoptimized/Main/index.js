import * as $runtime from "../runtime.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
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
          if (Data_Eq.eq(eqADict)(left._1)(right._1)) {
            if (Data_Eq.eq(eqBDict)(left._2)(right._2)) {
              return true;
            } else {
              return false;
            }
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
            const $scrutinee = Data_Ord.compare(ordADict)(left._1)(right._1);
            if ($scrutinee === "EQ") {
              const $scrutinee$1 = Data_Ord.compare(ordBDict)(left._2)(right._2);
              if ($scrutinee$1 === "EQ") {
                return "EQ";
              }
              const ordering = $scrutinee$1;
              return ordering;
            }
            const ordering$1 = $scrutinee;
            return ordering$1;
          }
          throw $runtime.patternFailure();
        };
      }
    };
  };
}
