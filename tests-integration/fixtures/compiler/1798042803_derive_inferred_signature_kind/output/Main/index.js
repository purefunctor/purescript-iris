import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as $runtime from "../runtime.js";
export const Proxy = "Proxy";
export const Leaf = "Leaf";
export const Node = ($value0) => ($value1) => ($value2) => ({
  tag: "Node",
  _1: $value0,
  _2: $value1,
  _3: $value2
});
export function eqTree(eqADict) {
  return { eq: (left) => {
    return (right) => {
      const eqTreeDict = /* @__PURE__ */ eqTree(eqADict);
      if (left === "Leaf" && right === "Leaf") {
        return true;
      }
      if (left.tag === "Node" && right.tag === "Node") {
        const { _1: left0, _2: left1, _3: left2 } = left;
        const { _1: right0, _2: right1, _3: right2 } = right;
        if (/* @__PURE__ */ Data_Eq.eq(eqTreeDict)(left0)(right0)) {
          if (/* @__PURE__ */ Data_Eq.eq(eqADict)(left1)(right1)) {
            if (/* @__PURE__ */ Data_Eq.eq(eqTreeDict)(left2)(right2)) {
              return true;
            } else {
              return false;
            }
          } else {
            return false;
          }
        } else {
          return false;
        }
      }
      return false;
    };
  } };
}
const $lazy_functorTree = $runtime.binding("functorTree", () => {
  return { map: ($function) => {
    return (value) => {
      if (value === "Leaf") {
        return "Leaf";
      }
      if (value.tag === "Node") {
        const { _1: field0, _2: field1, _3: field2 } = value;
        return {
          tag: "Node",
          _1: /* @__PURE__ */ Data_Functor.map($lazy_functorTree())((element) => $function(element))(field0),
          _2: $function(field1),
          _3: /* @__PURE__ */ Data_Functor.map($lazy_functorTree())((element$1) => $function(element$1))(field2)
        };
      }
      throw new Error("Pattern match failure");
    };
  } };
});
export const functorTree = $lazy_functorTree();
