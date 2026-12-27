import * as Data_Profunctor from "../Data.Profunctor/index.js";
import * as $runtime from "../runtime.js";
export const Function = ($value0) => ({
  tag: "Function",
  _1: $value0
});
export const NestedRight = ($value0) => ({
  tag: "NestedRight",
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
export const profunctorNestedRightType = /* @__PURE__ */ (() => {
  return { dimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "NestedRight") {
          const { _1: field0 } = value;
          return {
            tag: "NestedRight",
            _1: /* @__PURE__ */ Data_Profunctor.dimap(profunctorFunction)((unchanged) => unchanged)((element) => secondFunction(element))(field0)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
