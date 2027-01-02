import * as $runtime from "../runtime.js";
export const LeftDuplicate = ($value0) => ({
  tag: "LeftDuplicate",
  _1: $value0
});
export function foldableLeftDuplicateType(bifoldablePDict) {
  return {
    foldr: ($function) => {
      return (accumulator) => {
        return (value) => {
          if (value.tag === "LeftDuplicate") {
            return bifoldablePDict.bifoldr((element) => (accumulator$1) => $function(element)(accumulator$1))((ignored) => (accumulator$2) => accumulator$2)(accumulator)(value._1);
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldl: ($function$1) => {
      return (accumulator$3) => {
        return (value$1) => {
          if (value$1.tag === "LeftDuplicate") {
            return bifoldablePDict.bifoldl((accumulator$4) => (element$1) => $function$1(accumulator$4)(element$1))((accumulator$5) => (ignored$1) => accumulator$5)(accumulator$3)(value$1._1);
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return (value$2) => {
          if (value$2.tag === "LeftDuplicate") {
            return bifoldablePDict.bifoldMap(monoidMDict)((element$2) => $function$2(element$2))((ignored$2) => monoidMDict.mempty)(value$2._1);
          }
          throw $runtime.patternFailure();
        };
      };
    }
  };
}
