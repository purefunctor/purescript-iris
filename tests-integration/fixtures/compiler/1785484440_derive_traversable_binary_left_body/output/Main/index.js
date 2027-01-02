import * as $runtime from "../runtime.js";
import * as Data_Traversable from "../Data.Traversable/index.js";
export const LeftDuplicate = ($value0) => ({
  tag: "LeftDuplicate",
  _1: $value0
});
export function functorLeftDuplicateType(bifunctorPDict) {
  return { map: ($function) => {
    return ($leftDuplicate) => {
      if ($leftDuplicate.tag === "LeftDuplicate") {
        return {
          tag: "LeftDuplicate",
          _1: bifunctorPDict.bimap($function)((fixed) => fixed)($leftDuplicate._1)
        };
      } else {
        throw $runtime.patternFailure();
      }
    };
  } };
}
export function foldableLeftDuplicateType(bifoldablePDict) {
  return {
    foldr: ($function) => {
      return (initial) => {
        return ($leftDuplicate) => {
          if ($leftDuplicate.tag === "LeftDuplicate") {
            return bifoldablePDict.bifoldr($function)(($int) => (accumulated) => accumulated)(initial)($leftDuplicate._1);
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    },
    foldl: ($function$1) => {
      return (initial$1) => {
        return ($leftDuplicate$1) => {
          if ($leftDuplicate$1.tag === "LeftDuplicate") {
            return bifoldablePDict.bifoldl($function$1)((accumulated$1) => ($int$1) => accumulated$1)(initial$1)($leftDuplicate$1._1);
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return ($leftDuplicate$2) => {
          if ($leftDuplicate$2.tag === "LeftDuplicate") {
            return bifoldablePDict.bifoldMap(monoidMDict)($function$2)(($int$2) => monoidMDict.mempty)($leftDuplicate$2._1);
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    }
  };
}
export function traversableLeftDuplicateType(bitraversablePDict) {
  return {
    Functor0: () => functorLeftDuplicateType(bitraversablePDict.Bifunctor0()),
    Foldable1: () => foldableLeftDuplicateType(bitraversablePDict.Bifoldable1()),
    traverse: (applicativeMDict) => {
      return ($function) => {
        return (value) => {
          if (value.tag === "LeftDuplicate") {
            return applicativeMDict.Apply0().Functor0().map((field0Result) => ({
              tag: "LeftDuplicate",
              _1: field0Result
            }))(bitraversablePDict.bitraverse(applicativeMDict)((element) => $function(element))((unchanged) => applicativeMDict.pure(unchanged))(value._1));
          }
          throw $runtime.patternFailure();
        };
      };
    },
    sequence: (applicativeMDict$1) => (value$1) => Data_Traversable.traverse(traversableLeftDuplicateType(bitraversablePDict))(applicativeMDict$1)((effect0) => effect0)(value$1)
  };
}
