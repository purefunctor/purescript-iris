import * as $runtime from "../runtime.js";
import * as Data_Bitraversable from "../Data.Bitraversable/index.js";
export const Nested = ($value0) => ({
  tag: "Nested",
  _1: $value0
});
export function bifunctorNestedTypeType(bifunctorPDict) {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Nested") {
          return {
            tag: "Nested",
            _1: bifunctorPDict.bimap((element) => firstFunction(element))((element$1) => secondFunction(element$1))(value._1)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
}
export function bifoldableNestedTypeType(bifoldablePDict) {
  return {
    bifoldr: (firstFunction) => {
      return (secondFunction) => {
        return (accumulator) => {
          return (value) => {
            if (value.tag === "Nested") {
              return bifoldablePDict.bifoldr((element) => (accumulator$1) => firstFunction(element)(accumulator$1))((element$1) => (accumulator$2) => secondFunction(element$1)(accumulator$2))(accumulator)(value._1);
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
            if (value$1.tag === "Nested") {
              return bifoldablePDict.bifoldl((accumulator$4) => (element$2) => firstFunction$1(accumulator$4)(element$2))((accumulator$5) => (element$3) => secondFunction$1(accumulator$5)(element$3))(accumulator$3)(value$1._1);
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
            if (value$2.tag === "Nested") {
              return bifoldablePDict.bifoldMap(monoidMDict)((element$4) => firstFunction$2(element$4))((element$5) => secondFunction$2(element$5))(value$2._1);
            }
            throw $runtime.patternFailure();
          };
        };
      };
    }
  };
}
export function bitraversableNestedTypeType(bitraversablePDict) {
  return {
    Bifunctor0: () => bifunctorNestedTypeType(bitraversablePDict.Bifunctor0()),
    Bifoldable1: () => bifoldableNestedTypeType(bitraversablePDict.Bifoldable1()),
    bitraverse: (applicativeFDict) => {
      return (firstFunction) => {
        return (secondFunction) => {
          return (value) => {
            if (value.tag === "Nested") {
              return applicativeFDict.Apply0().Functor0().map((field0Result) => ({
                tag: "Nested",
                _1: field0Result
              }))(bitraversablePDict.bitraverse(applicativeFDict)((element) => firstFunction(element))((element$1) => secondFunction(element$1))(value._1));
            }
            throw $runtime.patternFailure();
          };
        };
      };
    },
    bisequence: (applicativeFDict$1) => (value$1) => Data_Bitraversable.bitraverse(bitraversableNestedTypeType(bitraversablePDict))(applicativeFDict$1)((effect0) => effect0)((effect1) => effect1)(value$1)
  };
}
