import * as $runtime from "../runtime.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Data_Bifoldable from "../Data.Bifoldable/index.js";
import * as Data_Bifunctor from "../Data.Bifunctor/index.js";
import * as Data_Bitraversable from "../Data.Bitraversable/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Show from "../Data.Show/index.js";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function eqPair(eqADict) {
  return (eqBDict) => {
    return { eq: (left) => {
      return (right) => {
        if (left.tag === "Pair" && right.tag === "Pair") {
          if (Data_Eq.eq(eqADict)(left._1)(right._1)) {
            if (Data_Eq.eq(eqBDict)(left._2)(right._2)) {
              return true;
            } else {
              return false;
            }
          } else {
            return false;
          }
        }
        throw $runtime.patternFailure();
      };
    } };
  };
}
const eqPairIntStringDict = /* @__PURE__ */ eqPair(Data_Eq.eqInt)(Data_Eq.eqString);
export const bifunctorPair = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Pair") {
          return {
            tag: "Pair",
            _1: firstFunction(value._1),
            _2: secondFunction(value._2)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
export const bifoldablePair = /* @__PURE__ */ (() => {
  return {
    bifoldr: (firstFunction) => {
      return (secondFunction) => {
        return (accumulator) => {
          return (value) => {
            if (value.tag === "Pair") {
              return firstFunction(value._1)(secondFunction(value._2)(accumulator));
            }
            throw $runtime.patternFailure();
          };
        };
      };
    },
    bifoldl: (firstFunction$1) => {
      return (secondFunction$1) => {
        return (accumulator$1) => {
          return (value$1) => {
            if (value$1.tag === "Pair") {
              return secondFunction$1(firstFunction$1(accumulator$1)(value$1._1))(value$1._2);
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
            if (value$2.tag === "Pair") {
              return Data_Semigroup.append(monoidMDict.Semigroup0())(firstFunction$2(value$2._1))(secondFunction$2(value$2._2));
            }
            throw $runtime.patternFailure();
          };
        };
      };
    }
  };
})();
export const bitraversablePair = /* @__PURE__ */ (() => {
  return {
    Bifunctor0: () => bifunctorPair,
    Bifoldable1: () => bifoldablePair,
    bitraverse: (applicativeFDict) => {
      return (firstFunction) => {
        return (secondFunction) => {
          return (value) => {
            const Apply0Dict = applicativeFDict.Apply0();
            if (value.tag === "Pair") {
              return Control_Apply.apply(Apply0Dict)(Data_Functor.map(Apply0Dict.Functor0())((field0Result) => (field1Result) => ({
                tag: "Pair",
                _1: field0Result,
                _2: field1Result
              }))(firstFunction(value._1)))(secondFunction(value._2));
            }
            throw $runtime.patternFailure();
          };
        };
      };
    },
    bisequence: (applicativeFDict$1) => (value$1) => Data_Bitraversable.bitraverse(bitraversablePair)(applicativeFDict$1)((effect0) => effect0)((effect1) => effect1)(value$1)
  };
})();
export const mapped = Data_Eq.eq(eqPairIntStringDict)(Data_Bifunctor.bimap(bifunctorPair)((section65) => section65 + (7 | 0) | 0)((section72) => section72 + "!")({
  tag: "Pair",
  _1: 3 | 0,
  _2: "right"
}))({
  tag: "Pair",
  _1: 10 | 0,
  _2: "right!"
});
export const folded = Data_Bifoldable.bifoldMap(bifoldablePair)(Data_Monoid.monoidString)(/* @__PURE__ */ Data_Show.show(Data_Show.showInt))(/* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn))({
  tag: "Pair",
  _1: 3 | 0,
  _2: "right"
});
export const traversed = Data_Eq.eq(Data_Maybe.eqMaybe(eqPairIntStringDict))(Data_Bitraversable.bitraverse(bitraversablePair)(Data_Maybe.applicativeMaybe)((a) => ({
  tag: "Just",
  _1: a + (7 | 0) | 0
}))((b) => ({
  tag: "Just",
  _1: b + "!"
}))({
  tag: "Pair",
  _1: 3 | 0,
  _2: "right"
}))({
  tag: "Just",
  _1: {
    tag: "Pair",
    _1: 10 | 0,
    _2: "right!"
  }
});
