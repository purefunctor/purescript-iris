import * as $runtime from "../runtime.js";
import "../Data.Bifunctor/index.js";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export const Nested = ($value0) => ({
  tag: "Nested",
  _1: $value0
});
export const bifunctorPair = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Pair") {
          const { _1: field0, _2: field1 } = value;
          return {
            tag: "Pair",
            _1: firstFunction(field0),
            _2: secondFunction(field1)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
export const contravariantNested = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "Nested") {
        const { _1: field0 } = value;
        let $result;
        $case: {
          if (field0.tag === "Pair") {
            const { _1: field0$1, _2: field1 } = field0;
            $result = {
              tag: "Pair",
              _1: (argument) => field0$1($function(argument)),
              _2: field1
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
  } };
})();
