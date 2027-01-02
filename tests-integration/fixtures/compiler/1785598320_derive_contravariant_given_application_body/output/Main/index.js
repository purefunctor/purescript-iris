import * as $runtime from "../runtime.js";
export const Nested = ($value0) => ({
  tag: "Nested",
  _1: $value0
});
export function contravariantNestedType(contravariantFDict) {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "Nested") {
        return {
          tag: "Nested",
          _1: contravariantFDict.cmap((element) => $function(element))(value._1)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
}
