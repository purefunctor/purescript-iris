import * as $runtime from "../runtime.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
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
export const Const2 = ($value0) => ({
  tag: "Const2",
  _1: $value0
});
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
export const bifoldableConst2TypeType = /* @__PURE__ */ (() => {
  return {
    bifoldr: (firstFunction) => {
      return (secondFunction) => {
        return (accumulator) => {
          return (value) => {
            if (value.tag === "Const2") {
              const { _1: field0 } = value;
              return accumulator;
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
            if (value$1.tag === "Const2") {
              const { _1: field0$1 } = value$1;
              return accumulator$1;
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
            if (value$2.tag === "Const2") {
              const { _1: field0$2 } = value$2;
              return /* @__PURE__ */ Data_Monoid.mempty(monoidMDict);
            }
            throw $runtime.patternFailure();
          };
        };
      };
    }
  };
})();
