import * as $runtime from "../runtime.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Bitraversable from "../Data.Bitraversable/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Traversable from "../Data.Traversable/index.js";
export const Wrap = ($value0) => ($value1) => ({
  tag: "Wrap",
  _1: $value0,
  _2: $value1
});
export function bifunctorWrapTypeType(functorFDict) {
  return (functorGDict) => {
    return { bimap: (firstFunction) => {
      return (secondFunction) => {
        return (value) => {
          if (value.tag === "Wrap") {
            return {
              tag: "Wrap",
              _1: Data_Functor.map(functorFDict)((element) => firstFunction(element))(value._1),
              _2: Data_Functor.map(functorGDict)((element$1) => secondFunction(element$1))(value._2)
            };
          }
          throw $runtime.patternFailure();
        };
      };
    } };
  };
}
export function bifoldableWrapTypeType(foldableFDict) {
  return (foldableGDict) => {
    return {
      bifoldr: (firstFunction) => {
        return (secondFunction) => {
          return (accumulator) => {
            return (value) => {
              if (value.tag === "Wrap") {
                return Data_Foldable.foldr(foldableFDict)((element) => (accumulator$1) => firstFunction(element)(accumulator$1))(Data_Foldable.foldr(foldableGDict)((element$1) => (accumulator$2) => secondFunction(element$1)(accumulator$2))(accumulator)(value._2))(value._1);
              }
              throw $runtime.patternFailure();
            };
          };
        };
      },
      bifoldl: (firstFunction$1) => {
        return (secondFunction$1) => {
          return (accumulator$3) => {
            return (value$1) => {
              if (value$1.tag === "Wrap") {
                return Data_Foldable.foldl(foldableGDict)((accumulator$4) => (element$2) => secondFunction$1(accumulator$4)(element$2))(Data_Foldable.foldl(foldableFDict)((accumulator$5) => (element$3) => firstFunction$1(accumulator$5)(element$3))(accumulator$3)(value$1._1))(value$1._2);
              }
              throw $runtime.patternFailure();
            };
          };
        };
      },
      bifoldMap: (monoidMDict) => {
        return (firstFunction$2) => {
          return (secondFunction$2) => {
            return (value$2) => {
              if (value$2.tag === "Wrap") {
                return Data_Semigroup.append(monoidMDict.Semigroup0())(Data_Foldable.foldMap(foldableFDict)(monoidMDict)((element$4) => firstFunction$2(element$4))(value$2._1))(Data_Foldable.foldMap(foldableGDict)(monoidMDict)((element$5) => secondFunction$2(element$5))(value$2._2));
              }
              throw $runtime.patternFailure();
            };
          };
        };
      }
    };
  };
}
export function bitraversableWrapTypeType(traversableFDict) {
  return (traversableGDict) => {
    return {
      Bifunctor0: () => bifunctorWrapTypeType(traversableFDict.Functor0())(traversableGDict.Functor0()),
      Bifoldable1: () => bifoldableWrapTypeType(traversableFDict.Foldable1())(traversableGDict.Foldable1()),
      bitraverse: (applicativeFDict) => {
        return (firstFunction) => {
          return (secondFunction) => {
            return (value) => {
              const Apply0Dict = applicativeFDict.Apply0();
              if (value.tag === "Wrap") {
                return Control_Apply.apply(Apply0Dict)(Data_Functor.map(Apply0Dict.Functor0())((field0Result) => (field1Result) => ({
                  tag: "Wrap",
                  _1: field0Result,
                  _2: field1Result
                }))(Data_Traversable.traverse(traversableFDict)(applicativeFDict)((element) => firstFunction(element))(value._1)))(Data_Traversable.traverse(traversableGDict)(applicativeFDict)((element$1) => secondFunction(element$1))(value._2));
              }
              throw $runtime.patternFailure();
            };
          };
        };
      },
      bisequence: (applicativeFDict$1) => (value$1) => Data_Bitraversable.bitraverse(bitraversableWrapTypeType(traversableFDict)(traversableGDict))(applicativeFDict$1)((effect0) => effect0)((effect1) => effect1)(value$1)
    };
  };
}
