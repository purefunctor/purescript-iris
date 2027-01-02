import * as $runtime from "../runtime.js";
export const Nested = ($value0) => ({
  tag: "Nested",
  _1: $value0
});
export function profunctorNestedTypeType(profunctorPDict) {
  return { dimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Nested") {
          return {
            tag: "Nested",
            _1: profunctorPDict.dimap((element) => firstFunction(element))((element$1) => secondFunction(element$1))(value._1)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
}
