import * as $runtime from "../runtime.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Category from "../Control.Category/index.js";
import "../Data.Bifoldable/index.js";
import "../Data.Bifunctor/index.js";
import * as Data_Bitraversable from "../Data.Bitraversable/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import "../Data.Monoid/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import "../Data.Show/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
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
          if (/* @__PURE__ */ Data_Eq.eq(eqADict)(left._1)(right._1)) {
            return /* @__PURE__ */ Data_Eq.eq(eqBDict)(left._2)(right._2);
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
              return /* @__PURE__ */ Data_Semigroup.append(/* @__PURE__ */ monoidMDict.Semigroup0())(firstFunction$2(value$2._1))(secondFunction$2(value$2._2));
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
            const Apply0Dict = /* @__PURE__ */ applicativeFDict.Apply0();
            if (value.tag === "Pair") {
              return /* @__PURE__ */ Control_Apply.apply(Apply0Dict)(/* @__PURE__ */ Data_Functor.map(/* @__PURE__ */ Apply0Dict.Functor0())((field0Result) => (field1Result) => ({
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
    bisequence: (applicativeFDict$1) => (value$1) => /* @__PURE__ */ Data_Bitraversable.bitraverse(bitraversablePair)(applicativeFDict$1)((effect0) => effect0)((effect1) => effect1)(value$1)
  };
})();
export const mapped = true;
export const folded = /* @__PURE__ */ (() => {
  const secondFunction = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
  return Data_Show_showIntImpl(3 | 0) + secondFunction("right");
})();
export const traversed = /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ Data_Maybe.eqMaybe(eqPairIntStringDict))(/* @__PURE__ */ Data_Bitraversable.bitraverse(bitraversablePair)(Data_Maybe.applicativeMaybe)((a) => ({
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
