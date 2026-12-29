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
          if (/* @__PURE__ */ Data_Eq.eq(eqADict)(left._1)(right._1)) {
            return /* @__PURE__ */ Data_Eq.eq(eqBDict)(left._2)(right._2);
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
      Eq0: () => /* @__PURE__ */ eqTuple(/* @__PURE__ */ ordADict.Eq0())(/* @__PURE__ */ ordBDict.Eq0()),
      compare: (left) => {
        return (right) => {
          if (left.tag === "Tuple" && right.tag === "Tuple") {
            const $scrutinee = /* @__PURE__ */ Data_Ord.compare(ordADict)(left._1)(right._1);
            if ($scrutinee === "EQ") {
              return /* @__PURE__ */ Data_Ord.compare(ordBDict)(left._2)(right._2);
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
