import * as $runtime from "../runtime.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const eqBox = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "Box" && right.tag === "Box") {
        if (Data_Eq.eq(Data_Eq.eqRec({})(Data_Eq.eqRowCons(Data_Eq.eqRowNil)({})({ reflectSymbol: ($proxy) => "value" })(Data_Eq.eqInt)))(left._1)(right._1)) {
          return true;
        } else {
          return false;
        }
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const ordBox = /* @__PURE__ */ (() => {
  return {
    Eq0: () => eqBox,
    compare: (left) => {
      return (right) => {
        if (left.tag === "Box" && right.tag === "Box") {
          const $scrutinee = Data_Ord.compare(Data_Ord.ordRecord({})(Data_Ord.ordRecordCons(Data_Ord.ordRecordNil)({})({ reflectSymbol: ($proxy) => "value" })(Data_Ord.ordInt)))(left._1)(right._1);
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
})();
