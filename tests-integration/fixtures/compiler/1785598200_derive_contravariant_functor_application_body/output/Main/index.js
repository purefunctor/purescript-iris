import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const BoxedPredicate = ($value0) => ({
  tag: "BoxedPredicate",
  _1: $value0
});
export const functorBox = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "Box") {
        return {
          tag: "Box",
          _1: $function(value._1)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const contravariantBoxedPredicate = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "BoxedPredicate") {
        const { _1: field0 } = value;
        let $result;
        $case: {
          if (field0.tag === "Box") {
            const { _1: field0$1 } = field0;
            $result = {
              tag: "Box",
              _1: (argument) => field0$1($function(argument))
            };
            break $case;
          }
          throw $runtime.patternFailure();
        }
        return {
          tag: "BoxedPredicate",
          _1: $result
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
