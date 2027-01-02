import * as $runtime from "../runtime.js";
import * as Data_Traversable from "../Data.Traversable/index.js";
export const Duplicate = ($value0) => ({
  tag: "Duplicate",
  _1: $value0
});
export function functorDuplicateType(bifunctorPDict) {
  return { map: ($function) => {
    return ($duplicate) => {
      if ($duplicate.tag === "Duplicate") {
        return {
          tag: "Duplicate",
          _1: bifunctorPDict.bimap($function)($function)($duplicate._1)
        };
      } else {
        throw $runtime.patternFailure();
      }
    };
  } };
}
export function foldableDuplicateType(bifoldablePDict) {
  return {
    foldr: ($function) => {
      return (initial) => {
        return ($duplicate) => {
          if ($duplicate.tag === "Duplicate") {
            return bifoldablePDict.bifoldr($function)($function)(initial)($duplicate._1);
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    },
    foldl: ($function$1) => {
      return (initial$1) => {
        return ($duplicate$1) => {
          if ($duplicate$1.tag === "Duplicate") {
            return bifoldablePDict.bifoldl($function$1)($function$1)(initial$1)($duplicate$1._1);
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return ($duplicate$2) => {
          if ($duplicate$2.tag === "Duplicate") {
            return bifoldablePDict.bifoldMap(monoidMDict)($function$2)($function$2)($duplicate$2._1);
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    }
  };
}
export function traversableDuplicateType(bitraversablePDict) {
  return {
    Functor0: () => functorDuplicateType(bitraversablePDict.Bifunctor0()),
    Foldable1: () => foldableDuplicateType(bitraversablePDict.Bifoldable1()),
    traverse: (applicativeMDict) => {
      return ($function) => {
        return (value) => {
          if (value.tag === "Duplicate") {
            return applicativeMDict.Apply0().Functor0().map((field0Result) => ({
              tag: "Duplicate",
              _1: field0Result
            }))(bitraversablePDict.bitraverse(applicativeMDict)((element) => $function(element))((element$1) => $function(element$1))(value._1));
          }
          throw $runtime.patternFailure();
        };
      };
    },
    sequence: (applicativeMDict$1) => (value$1) => Data_Traversable.traverse(traversableDuplicateType(bitraversablePDict))(applicativeMDict$1)((effect0) => effect0)(value$1)
  };
}
