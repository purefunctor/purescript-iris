import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Data_Bifoldable from "../Data.Bifoldable/index.js";
import * as Data_Bifunctor from "../Data.Bifunctor/index.js";
import * as Data_Bitraversable from "../Data.Bitraversable/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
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
          _1: Data_Bifunctor.bimap(bifunctorPDict)($function)((fixed) => fixed)($leftDuplicate._1)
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
            return Data_Bifoldable.bifoldr(bifoldablePDict)($function)(($int) => (accumulated) => accumulated)(initial)($leftDuplicate._1);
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
            return Data_Bifoldable.bifoldl(bifoldablePDict)($function$1)((accumulated$1) => ($int$1) => accumulated$1)(initial$1)($leftDuplicate$1._1);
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
            return Data_Bifoldable.bifoldMap(bifoldablePDict)(monoidMDict)($function$2)(($int$2) => Data_Monoid.mempty(monoidMDict))($leftDuplicate$2._1);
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
            return Data_Functor.map(applicativeMDict.Apply0().Functor0())((field0Result) => ({
              tag: "LeftDuplicate",
              _1: field0Result
            }))(Data_Bitraversable.bitraverse(bitraversablePDict)(applicativeMDict)((element) => $function(element))((unchanged) => Control_Applicative.pure(applicativeMDict)(unchanged))(value._1));
          }
          throw $runtime.patternFailure();
        };
      };
    },
    sequence: (applicativeMDict$1) => (value$1) => Data_Traversable.traverse(traversableLeftDuplicateType(bitraversablePDict))(applicativeMDict$1)((effect0) => effect0)(value$1)
  };
}
