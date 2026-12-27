import "../Data.Foldable/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as $runtime from "../runtime.js";
export const Product = ($value0) => ($value1) => ({
  tag: "Product",
  _1: $value0,
  _2: $value1
});
export const RightNested = ($value0) => ({
  tag: "RightNested",
  _1: $value0
});
export const bifoldableProduct = /* @__PURE__ */ (() => {
  return {
    bifoldr: (firstFunction) => {
      return (secondFunction) => {
        return (accumulator) => {
          return (value) => {
            if (value.tag === "Product") {
              const { _1: field0, _2: field1 } = value;
              return firstFunction(field0)(secondFunction(field1)(accumulator));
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
            if (value$1.tag === "Product") {
              const { _1: field0$1, _2: field1$1 } = value$1;
              return secondFunction$1(firstFunction$1(accumulator$1)(field0$1))(field1$1);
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
            if (value$2.tag === "Product") {
              const { _1: field0$2, _2: field1$2 } = value$2;
              return /* @__PURE__ */ Data_Semigroup.append(/* @__PURE__ */ monoidMDict.Semigroup0())(firstFunction$2(field0$2))(secondFunction$2(field1$2));
            }
            throw $runtime.patternFailure();
          };
        };
      };
    }
  };
})();
export const foldableProductInt = /* @__PURE__ */ (() => {
  return {
    foldr: ($function) => {
      return (accumulator) => {
        return (value) => {
          if (value.tag === "Product") {
            const { _1: field0, _2: field1 } = value;
            return $function(field1)(accumulator);
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldl: ($function$1) => {
      return (accumulator$1) => {
        return (value$1) => {
          if (value$1.tag === "Product") {
            const { _1: field0$1, _2: field1$1 } = value$1;
            return $function$1(accumulator$1)(field1$1);
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return (value$2) => {
          if (value$2.tag === "Product") {
            const { _1: field0$2, _2: field1$2 } = value$2;
            return $function$2(field1$2);
          }
          throw $runtime.patternFailure();
        };
      };
    }
  };
})();
export const foldableRightNested = /* @__PURE__ */ (() => {
  return {
    foldr: ($function) => {
      return (accumulator) => {
        return (value) => {
          if (value.tag === "RightNested") {
            const { _1: field0 } = value;
            if (field0.tag === "Product") {
              const { _1: field0$1, _2: field1 } = field0;
              return $function(field1)(accumulator);
            }
            throw $runtime.patternFailure();
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldl: ($function$1) => {
      return (accumulator$1) => {
        return (value$1) => {
          if (value$1.tag === "RightNested") {
            const { _1: field0$2 } = value$1;
            if (field0$2.tag === "Product") {
              const { _1: field0$3, _2: field1$1 } = field0$2;
              return $function$1(accumulator$1)(field1$1);
            }
            throw $runtime.patternFailure();
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return (value$2) => {
          if (value$2.tag === "RightNested") {
            const { _1: field0$4 } = value$2;
            if (field0$4.tag === "Product") {
              const { _1: field0$5, _2: field1$2 } = field0$4;
              return $function$2(field1$2);
            }
            throw $runtime.patternFailure();
          }
          throw $runtime.patternFailure();
        };
      };
    }
  };
})();
