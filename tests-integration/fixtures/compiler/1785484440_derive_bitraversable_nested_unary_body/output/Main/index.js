import * as $runtime from "../runtime.js";
import * as Data_Bitraversable from "../Data.Bitraversable/index.js";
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
              _1: functorFDict.map((element) => firstFunction(element))(value._1),
              _2: functorGDict.map((element$1) => secondFunction(element$1))(value._2)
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
                return foldableFDict.foldr((element) => (accumulator$1) => firstFunction(element)(accumulator$1))(foldableGDict.foldr((element$1) => (accumulator$2) => secondFunction(element$1)(accumulator$2))(accumulator)(value._2))(value._1);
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
                return foldableGDict.foldl((accumulator$4) => (element$2) => secondFunction$1(accumulator$4)(element$2))(foldableFDict.foldl((accumulator$5) => (element$3) => firstFunction$1(accumulator$5)(element$3))(accumulator$3)(value$1._1))(value$1._2);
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
                return monoidMDict.Semigroup0().append(foldableFDict.foldMap(monoidMDict)((element$4) => firstFunction$2(element$4))(value$2._1))(foldableGDict.foldMap(monoidMDict)((element$5) => secondFunction$2(element$5))(value$2._2));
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
                return Apply0Dict.apply(Apply0Dict.Functor0().map((field0Result) => (field1Result) => ({
                  tag: "Wrap",
                  _1: field0Result,
                  _2: field1Result
                }))(traversableFDict.traverse(applicativeFDict)((element) => firstFunction(element))(value._1)))(traversableGDict.traverse(applicativeFDict)((element$1) => secondFunction(element$1))(value._2));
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
