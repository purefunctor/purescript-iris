import * as Data_Function from "../Data.Function/index.js";
import * as Data_Show_Generic from "../Data.Show.Generic/index.js";
export const Leaf = "Leaf";
export const Node = ($value0) => ($value1) => ({
  tag: "Node",
  _1: $value0,
  _2: $value1
});
export function showTree(showADict) {
  return { show: /* @__PURE__ */ Data_Show_Generic.genericShow(genericTreeSumConstructorNoArgumentsConstructorProductArgumentArgumentTree)(/* @__PURE__ */ Data_Show_Generic.genericShowSum(/* @__PURE__ */ Data_Show_Generic.genericShowConstructor(Data_Show_Generic.genericShowArgsNoArguments)({ reflectSymbol: ($proxy) => "Leaf" }))(/* @__PURE__ */ Data_Show_Generic.genericShowConstructor(/* @__PURE__ */ Data_Show_Generic.genericShowArgsProduct(/* @__PURE__ */ Data_Show_Generic.genericShowArgsArgument(showADict))(/* @__PURE__ */ Data_Show_Generic.genericShowArgsArgument(/* @__PURE__ */ showTree(showADict))))({ reflectSymbol: ($proxy) => "Node" }))) };
}
export function walk(dictionary) {
  return dictionary.walk;
}
export function walkArray(walkADict) {
  return { walk: helper };
}
export const genericTreeSumConstructorNoArgumentsConstructorProductArgumentArgumentTree = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      if (representation.tag === "Inl" && representation._1 === "NoArguments") {
        return "Leaf";
      }
      if (representation.tag === "Inr" && representation._1.tag === "Product") {
        const { _1: field0, _2: field1 } = representation._1;
        return {
          tag: "Node",
          _1: field0,
          _2: field1
        };
      }
      throw new Error("Pattern match failure");
    },
    from: (value) => {
      if (value === "Leaf") {
        return {
          tag: "Inl",
          _1: "NoArguments"
        };
      }
      if (value.tag === "Node") {
        const { _1: field0$1, _2: field1$1 } = value;
        return {
          tag: "Inr",
          _1: {
            tag: "Product",
            _1: field0$1,
            _2: field1$1
          }
        };
      }
      throw new Error("Pattern match failure");
    }
  };
})();
export const walkInt = { walk: (n) => n };
export const size = false ? /* @__PURE__ */ walk(/* @__PURE__ */ walkArray(walkInt))([1 | 0]) : 3 | 0;
export const helper = Data_Function.const(size);
