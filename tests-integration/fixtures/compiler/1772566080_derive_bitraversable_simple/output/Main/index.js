import * as $runtime from "../runtime.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Bitraversable from "../Data.Bitraversable/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
export const Left = ($value0) => ({
  tag: "Left",
  _1: $value0
});
export const Right = ($value0) => ({
  tag: "Right",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export const bifunctorEither = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Left") {
          return {
            tag: "Left",
            _1: firstFunction(value._1)
          };
        }
        if (value.tag === "Right") {
          return {
            tag: "Right",
            _1: secondFunction(value._1)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
export const bifoldableEither = /* @__PURE__ */ (() => {
  return {
    bifoldr: (firstFunction) => {
      return (secondFunction) => {
        return (accumulator) => {
          return (value) => {
            if (value.tag === "Left") {
              return firstFunction(value._1)(accumulator);
            }
            if (value.tag === "Right") {
              return secondFunction(value._1)(accumulator);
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
            if (value$1.tag === "Left") {
              return firstFunction$1(accumulator$1)(value$1._1);
            }
            if (value$1.tag === "Right") {
              return secondFunction$1(accumulator$1)(value$1._1);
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
            if (value$2.tag === "Left") {
              return firstFunction$2(value$2._1);
            }
            if (value$2.tag === "Right") {
              return secondFunction$2(value$2._1);
            }
            throw $runtime.patternFailure();
          };
        };
      };
    }
  };
})();
export const bitraversableEither = /* @__PURE__ */ (() => {
  return {
    Bifunctor0: () => bifunctorEither,
    Bifoldable1: () => bifoldableEither,
    bitraverse: (applicativeFDict) => {
      return (firstFunction) => {
        return (secondFunction) => {
          return (value) => {
            const Functor0Dict = /* @__PURE__ */ (/* @__PURE__ */ applicativeFDict.Apply0()).Functor0();
            if (value.tag === "Left") {
              return /* @__PURE__ */ Data_Functor.map(Functor0Dict)((field0Result) => ({
                tag: "Left",
                _1: field0Result
              }))(firstFunction(value._1));
            }
            if (value.tag === "Right") {
              return /* @__PURE__ */ Data_Functor.map(Functor0Dict)((field0Result$1) => ({
                tag: "Right",
                _1: field0Result$1
              }))(secondFunction(value._1));
            }
            throw $runtime.patternFailure();
          };
        };
      };
    },
    bisequence: (applicativeFDict$1) => (value$1) => /* @__PURE__ */ Data_Bitraversable.bitraverse(bitraversableEither)(applicativeFDict$1)((effect0) => effect0)((effect1) => effect1)(value$1)
  };
})();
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
