import * as $runtime from "../runtime.js";
import * as Data_Generic_Rep from "../Data.Generic.Rep/index.js";
import * as Data_Newtype from "../Data.Newtype/index.js";
export const Empty = "Empty";
export const Single = ($value0) => ({
  tag: "Single",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function roundTrip(value) {
  return Data_Generic_Rep.to(genericChoiceSumConstructorNoArgumentsSumConstructorArgumentIntConstructorProductArgumentIntArgumentInt)(Data_Generic_Rep.from(genericChoiceSumConstructorNoArgumentsSumConstructorArgumentIntConstructorProductArgumentIntArgumentInt)(value));
}
export const newtypeIdentifierInt = { Coercible0: () => ({}) };
export const wrapped = 42 | 0;
export const unwrapped = Data_Newtype.unwrap(newtypeIdentifierInt)(wrapped);
export const genericChoiceSumConstructorNoArgumentsSumConstructorArgumentIntConstructorProductArgumentIntArgumentInt = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      if (representation.tag === "Inl" && representation._1 === "NoArguments") {
        return "Empty";
      }
      if (representation.tag === "Inr" && representation._1.tag === "Inl") {
        const { _1: field0 } = representation._1;
        return {
          tag: "Single",
          _1: field0
        };
      }
      if (representation.tag === "Inr" && representation._1.tag === "Inr" && representation._1._1.tag === "Product") {
        const { _1: field0$1, _2: field1 } = representation._1._1;
        return {
          tag: "Pair",
          _1: field0$1,
          _2: field1
        };
      }
      throw $runtime.patternFailure();
    },
    from: (value) => {
      if (value === "Empty") {
        return {
          tag: "Inl",
          _1: "NoArguments"
        };
      }
      if (value.tag === "Single") {
        return {
          tag: "Inr",
          _1: {
            tag: "Inl",
            _1: value._1
          }
        };
      }
      if (value.tag === "Pair") {
        return {
          tag: "Inr",
          _1: {
            tag: "Inr",
            _1: {
              tag: "Product",
              _1: value._1,
              _2: value._2
            }
          }
        };
      }
      throw $runtime.patternFailure();
    }
  };
})();
export const emptyRoundTrip = roundTrip("Empty");
export const singleRoundTrip = roundTrip({
  tag: "Single",
  _1: 6 | 0
});
export const pairRoundTrip = roundTrip({
  tag: "Pair",
  _1: 7 | 0,
  _2: 8 | 0
});
export const genericVoidNoConstructors = /* @__PURE__ */ (() => {
  return {
    to: (value) => {
      return Data_Generic_Rep.to(genericVoidNoConstructors)(value);
    },
    from: (value$1) => {
      return Data_Generic_Rep.from(genericVoidNoConstructors)(value$1);
    }
  };
})();
