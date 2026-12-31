import * as $runtime from "../runtime.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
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
            _1: Data_Functor.map(functorFDict)((element) => Data_Functor.map(functorGDict)((element$1) => $function(element$1))(element))(value._1)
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
              return Data_Foldable.foldr(foldableFDict)((element) => (accumulator$1) => Data_Foldable.foldr(foldableGDict)((element$1) => (accumulator$2) => $function(element$1)(accumulator$2))(accumulator$1)(element))(accumulator)(value._1);
            }
            throw $runtime.patternFailure();
          };
        };
      },
      foldl: ($function$1) => {
        return (accumulator$3) => {
          return (value$1) => {
            if (value$1.tag === "Compose") {
              return Data_Foldable.foldl(foldableFDict)((accumulator$4) => (element$2) => Data_Foldable.foldl(foldableGDict)((accumulator$5) => (element$3) => $function$1(accumulator$5)(element$3))(accumulator$4)(element$2))(accumulator$3)(value$1._1);
            }
            throw $runtime.patternFailure();
          };
        };
      },
      foldMap: (monoidMDict) => {
        return ($function$2) => {
          return (value$2) => {
            if (value$2.tag === "Compose") {
              return Data_Foldable.foldMap(foldableFDict)(monoidMDict)((element$4) => Data_Foldable.foldMap(foldableGDict)(monoidMDict)((element$5) => $function$2(element$5))(element$4))(value$2._1);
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
              return Data_Functor.map(applicativeMDict.Apply0().Functor0())((field0Result) => ({
                tag: "Compose",
                _1: field0Result
              }))(Data_Traversable.traverse(traversableFDict)(applicativeMDict)((element) => Data_Traversable.traverse(traversableGDict)(applicativeMDict)((element$1) => $function(element$1))(element))(value._1));
            }
            throw $runtime.patternFailure();
          };
        };
      },
      sequence: (applicativeMDict$1) => (value$1) => Data_Traversable.traverse(traversableComposeTypeType(traversableFDict)(traversableGDict))(applicativeMDict$1)((effect0) => effect0)(value$1)
    };
  };
}
