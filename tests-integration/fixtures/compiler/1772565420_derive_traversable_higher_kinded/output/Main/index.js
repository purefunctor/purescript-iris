import * as $runtime from "../runtime.js";
import * as Data_Traversable from "../Data.Traversable/index.js";
export const Compose = ($value0) => ({
  tag: "Compose",
  _1: $value0
});
export function functorComposeTypeType(functorFDict) {
  return (functorGDict) => {
    return { map: ($function) => {
      return (value) => {
        if (value.tag === "Compose") {
          return {
            tag: "Compose",
            _1: functorFDict.map((element) => functorGDict.map((element$1) => $function(element$1))(element))(value._1)
          };
        }
        throw $runtime.patternFailure();
      };
    } };
  };
}
export function foldableComposeTypeType(foldableFDict) {
  return (foldableGDict) => {
    return {
      foldr: ($function) => {
        return (accumulator) => {
          return (value) => {
            if (value.tag === "Compose") {
              return foldableFDict.foldr((element) => (accumulator$1) => foldableGDict.foldr((element$1) => (accumulator$2) => $function(element$1)(accumulator$2))(accumulator$1)(element))(accumulator)(value._1);
            }
            throw $runtime.patternFailure();
          };
        };
      },
      foldl: ($function$1) => {
        return (accumulator$3) => {
          return (value$1) => {
            if (value$1.tag === "Compose") {
              return foldableFDict.foldl((accumulator$4) => (element$2) => foldableGDict.foldl((accumulator$5) => (element$3) => $function$1(accumulator$5)(element$3))(accumulator$4)(element$2))(accumulator$3)(value$1._1);
            }
            throw $runtime.patternFailure();
          };
        };
      },
      foldMap: (monoidMDict) => {
        return ($function$2) => {
          return (value$2) => {
            if (value$2.tag === "Compose") {
              return foldableFDict.foldMap(monoidMDict)((element$4) => foldableGDict.foldMap(monoidMDict)((element$5) => $function$2(element$5))(element$4))(value$2._1);
            }
            throw $runtime.patternFailure();
          };
        };
      }
    };
  };
}
export function traversableComposeTypeType(traversableFDict) {
  return (traversableGDict) => {
    return {
      Functor0: () => functorComposeTypeType(traversableFDict.Functor0())(traversableGDict.Functor0()),
      Foldable1: () => foldableComposeTypeType(traversableFDict.Foldable1())(traversableGDict.Foldable1()),
      traverse: (applicativeMDict) => {
        return ($function) => {
          return (value) => {
            if (value.tag === "Compose") {
              return applicativeMDict.Apply0().Functor0().map((field0Result) => ({
                tag: "Compose",
                _1: field0Result
              }))(traversableFDict.traverse(applicativeMDict)((element) => traversableGDict.traverse(applicativeMDict)((element$1) => $function(element$1))(element))(value._1));
            }
            throw $runtime.patternFailure();
          };
        };
      },
      sequence: (applicativeMDict$1) => (value$1) => Data_Traversable.traverse(traversableComposeTypeType(traversableFDict)(traversableGDict))(applicativeMDict$1)((effect0) => effect0)(value$1)
    };
  };
}
