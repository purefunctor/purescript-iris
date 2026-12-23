import * as Data_Function from "../Data.Function/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Show_Generic from "../Data.Show.Generic/index.js";
import * as $runtime from "../runtime.js";
export const Leaf = "Leaf";
export const Node = ($value0) => ($value1) => ({
  tag: "Node",
  _1: $value0,
  _2: $value1
});
export const Base = "Base";
const $lazy_showTree = $runtime.binding("showTree", () => {
  return { show: /* @__PURE__ */ Data_Show_Generic.genericShow(genericTreeSumConstructorNoArgumentsConstructorProductArgumentTreeArgumentTree)(/* @__PURE__ */ Data_Show_Generic.genericShowSum(/* @__PURE__ */ Data_Show_Generic.genericShowConstructor(Data_Show_Generic.genericShowArgsNoArguments)({ reflectSymbol: ($proxy) => "Leaf" }))(/* @__PURE__ */ Data_Show_Generic.genericShowConstructor(/* @__PURE__ */ Data_Show_Generic.genericShowArgsProduct(/* @__PURE__ */ Data_Show_Generic.genericShowArgsArgument($lazy_showTree()))(/* @__PURE__ */ Data_Show_Generic.genericShowArgsArgument($lazy_showTree())))({ reflectSymbol: ($proxy) => "Node" }))) };
});
const $lazy_semigroupBase = $runtime.binding("semigroupBase", () => {
  return { append: Data_Function.const(($base) => (value) => value)(/* @__PURE__ */ Data_Monoid.mempty($lazy_monoidBase())) };
});
const $lazy_monoidBase = $runtime.binding("monoidBase", () => {
  return {
    Semigroup0: () => $lazy_semigroupBase(),
    mempty: /* @__PURE__ */ Data_Semigroup.append($lazy_semigroupBase())("Base")("Base")
  };
});
export const genericTreeSumConstructorNoArgumentsConstructorProductArgumentTreeArgumentTree = /* @__PURE__ */ (() => {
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
export const showTree = $lazy_showTree();
export const semigroupBase = $lazy_semigroupBase();
export const monoidBase = $lazy_monoidBase();
