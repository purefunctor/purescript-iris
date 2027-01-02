import * as $runtime from "../runtime.js";
import * as Data_Profunctor from "../Data.Profunctor/index.js";
export const Function = ($value0) => ({
  tag: "Function",
  _1: $value0
});
export const DoubleInput = ($value0) => ({
  tag: "DoubleInput",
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
const profunctorFunctionDictDimap = /* @__PURE__ */ Data_Profunctor.dimap(profunctorFunction);
export const functorDoubleInput = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "DoubleInput") {
        return {
          tag: "DoubleInput",
          _1: profunctorFunctionDictDimap((element) => {
            if (element.tag === "Function") {
              const { _1: field0 } = element;
              return {
                tag: "Function",
                _1: (argument) => field0($function(argument))
              };
            }
            throw $runtime.patternFailure();
          })((unchanged) => unchanged)(value._1)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
