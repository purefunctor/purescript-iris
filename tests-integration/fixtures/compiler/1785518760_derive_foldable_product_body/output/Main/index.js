import * as $runtime from "../runtime.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
export const Product = ($value0) => ($value1) => ($value2) => ($value3) => ({
  tag: "Product",
  _1: $value0,
  _2: $value1,
  _3: $value2,
  _4: $value3
});
export const foldableProduct = /* @__PURE__ */ (() => {
  return {
    foldr: ($function) => {
      return (accumulator) => {
        return (value) => {
          if (value.tag === "Product") {
            const { _2: field1 } = value;
            return $function(value._1)($function(value._3)($function(value._4)(accumulator)));
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldl: ($function$1) => {
      return (accumulator$1) => {
        return (value$1) => {
          if (value$1.tag === "Product") {
            const { _2: field1$1 } = value$1;
            return $function$1($function$1($function$1(accumulator$1)(value$1._1))(value$1._3))(value$1._4);
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return (value$2) => {
          const Semigroup0Dict = /* @__PURE__ */ monoidMDict.Semigroup0();
          if (value$2.tag === "Product") {
            const { _2: field1$2 } = value$2;
            return /* @__PURE__ */ Data_Semigroup.append(Semigroup0Dict)($function$2(value$2._1))(/* @__PURE__ */ Data_Semigroup.append(Semigroup0Dict)($function$2(value$2._3))($function$2(value$2._4)));
          }
          throw $runtime.patternFailure();
        };
      };
    }
  };
})();
