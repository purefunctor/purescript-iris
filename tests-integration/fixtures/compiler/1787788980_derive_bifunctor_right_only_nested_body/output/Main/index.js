import * as $runtime from "../runtime.js";
import "../Data.Bifunctor/index.js";
export const RightOnly = ($value0) => ({
  tag: "RightOnly",
  _1: $value0
});
export const NestedRightOnly = ($value0) => ({
  tag: "NestedRightOnly",
  _1: $value0
});
export const bifunctorRightOnlyType = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "RightOnly") {
          return {
            tag: "RightOnly",
            _1: secondFunction(value._1)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
export const bifunctorNestedRightOnlyType = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "NestedRightOnly") {
          const { _1: field0 } = value;
          let $result;
          $case: {
            if (field0.tag === "RightOnly") {
              $result = {
                tag: "RightOnly",
                _1: secondFunction(field0._1)
              };
              break $case;
            }
            throw $runtime.patternFailure();
          }
          return {
            tag: "NestedRightOnly",
            _1: $result
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
