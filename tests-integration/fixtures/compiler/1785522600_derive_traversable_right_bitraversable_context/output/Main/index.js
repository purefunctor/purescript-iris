import * as $runtime from "../runtime.js";
import * as Data_Traversable from "../Data.Traversable/index.js";
export const RightNested = ($value0) => ({
  tag: "RightNested",
  _1: $value0
});
export function functorRightNestedType(bifunctorPDict) {
  return { map: ($function) => {
    return ($rightNested) => {
      if ($rightNested.tag === "RightNested") {
        return {
          tag: "RightNested",
          _1: bifunctorPDict.bimap((fixed) => fixed)($function)($rightNested._1)
        };
      } else {
        throw $runtime.patternFailure();
      }
    };
  } };
}
export function foldableRightNestedType(bifoldablePDict) {
  return {
    foldr: ($function) => {
      return (initial) => {
        return ($rightNested) => {
          if ($rightNested.tag === "RightNested") {
            return bifoldablePDict.bifoldr(($int) => (accumulated) => accumulated)($function)(initial)($rightNested._1);
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    },
    foldl: ($function$1) => {
      return (initial$1) => {
        return ($rightNested$1) => {
          if ($rightNested$1.tag === "RightNested") {
            return bifoldablePDict.bifoldl((accumulated$1) => ($int$1) => accumulated$1)($function$1)(initial$1)($rightNested$1._1);
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return ($rightNested$2) => {
          if ($rightNested$2.tag === "RightNested") {
            return bifoldablePDict.bifoldMap(monoidMDict)(($int$2) => monoidMDict.mempty)($function$2)($rightNested$2._1);
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    }
  };
}
export function traversableRightNestedType(bitraversablePDict) {
  return {
    Functor0: () => functorRightNestedType(bitraversablePDict.Bifunctor0()),
    Foldable1: () => foldableRightNestedType(bitraversablePDict.Bifoldable1()),
    traverse: (applicativeMDict) => {
      return ($function) => {
        return (value) => {
          if (value.tag === "RightNested") {
            return applicativeMDict.Apply0().Functor0().map((field0Result) => ({
              tag: "RightNested",
              _1: field0Result
            }))(bitraversablePDict.bitraverse(applicativeMDict)((unchanged) => applicativeMDict.pure(unchanged))((element) => $function(element))(value._1));
          }
          throw $runtime.patternFailure();
        };
      };
    },
    sequence: (applicativeMDict$1) => (value$1) => Data_Traversable.traverse(traversableRightNestedType(bitraversablePDict))(applicativeMDict$1)((effect0) => effect0)(value$1)
  };
}
