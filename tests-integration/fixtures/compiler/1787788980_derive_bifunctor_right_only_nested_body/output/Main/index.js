import "../Data.Bifunctor/index.js";
import * as $runtime from "../runtime.js";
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
          const { _1: field0 } = value;
          return {
            tag: "RightOnly",
            _1: secondFunction(field0)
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
              const { _1: field0$1 } = field0;
              $result = {
                tag: "RightOnly",
                _1: secondFunction(field0$1)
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
