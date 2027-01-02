import * as $runtime from "../runtime.js";
import "../Data.Profunctor/index.js";
export const Function = ($value0) => ({
  tag: "Function",
  _1: $value0
});
export const Nested = ($value0) => ({
  tag: "Nested",
  _1: $value0
});
export const profunctorFunction = /* @__PURE__ */ (() => {
  return { dimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Function") {
          const { _1: field0 } = value;
          return {
            tag: "Function",
            _1: (argument) => secondFunction(field0(firstFunction(argument)))
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
export const profunctorNested = /* @__PURE__ */ (() => {
  return { dimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Nested") {
          const { _1: field0 } = value;
          let $result;
          $case: {
            if (field0.tag === "Function") {
              const { _1: field0$1 } = field0;
              $result = {
                tag: "Function",
                _1: (argument) => secondFunction(field0$1(firstFunction(argument)))
              };
              break $case;
            }
            throw $runtime.patternFailure();
          }
          return {
            tag: "Nested",
            _1: $result
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
