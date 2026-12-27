import "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as $runtime from "../runtime.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const eqBox = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "Box" && right.tag === "Box") {
        const { _1: left0 } = left;
        const { _1: right0 } = right;
        return left0.value === right0.value;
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
          const { _1: left0 } = left;
          const { _1: right0 } = right;
          const left$1 = /* @__PURE__ */ Data_Ord.compare(Data_Ord.ordInt)(left0.value)(right0.value);
          let $result;
          $case: {
            if (left$1 === "EQ") {
              $result = true;
              break $case;
            }
            $result = false;
            break $case;
          }
          if ($result === false) {
            return left$1;
          } else {
            return "EQ";
          }
        }
        throw $runtime.patternFailure();
      };
    }
  };
})();
