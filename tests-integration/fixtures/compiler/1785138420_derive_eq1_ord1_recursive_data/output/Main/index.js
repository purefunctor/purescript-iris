import * as $runtime from "../runtime.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export const Nil = "Nil";
export const Cons = ($value0) => ($value1) => ({
  tag: "Cons",
  _1: $value0,
  _2: $value1
});
export const Leaf = ($value0) => ({
  tag: "Leaf",
  _1: $value0
});
export const Branch = ($value0) => ($value1) => ({
  tag: "Branch",
  _1: $value0,
  _2: $value1
});
export function eqList(eqADict) {
  return { eq: (left) => {
    return (right) => {
      if (left === "Nil" && right === "Nil") {
        return true;
      }
      if (left.tag === "Cons" && right.tag === "Cons") {
        if (/* @__PURE__ */ Data_Eq.eq(eqADict)(left._1)(right._1)) {
          return /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ eqList(eqADict))(left._2)(right._2);
        } else {
          return false;
        }
      }
      return false;
    };
  } };
}
export function ordList(ordADict) {
  return {
    Eq0: () => /* @__PURE__ */ eqList(/* @__PURE__ */ ordADict.Eq0()),
    compare: (left) => {
      return (right) => {
        if (left === "Nil" && right === "Nil") {
          return "EQ";
        }
        if (left === "Nil") {
          return "LT";
        }
        if (right === "Nil") {
          return "GT";
        }
        if (left.tag === "Cons" && right.tag === "Cons") {
          const $scrutinee = /* @__PURE__ */ Data_Ord.compare(ordADict)(left._1)(right._1);
          if ($scrutinee === "EQ") {
            return /* @__PURE__ */ Data_Ord.compare(/* @__PURE__ */ ordList(ordADict))(left._2)(right._2);
          }
          const ordering = $scrutinee;
          return ordering;
        }
        throw $runtime.patternFailure();
      };
    }
  };
}
export function eqTree(eqADict) {
  return { eq: (left) => {
    return (right) => {
      const eqTreeDict = /* @__PURE__ */ eqTree(eqADict);
      if (left.tag === "Leaf" && right.tag === "Leaf") {
        return /* @__PURE__ */ Data_Eq.eq(eqADict)(left._1)(right._1);
      }
      if (left.tag === "Branch" && right.tag === "Branch") {
        if (/* @__PURE__ */ Data_Eq.eq(eqTreeDict)(left._1)(right._1)) {
          return /* @__PURE__ */ Data_Eq.eq(eqTreeDict)(left._2)(right._2);
        } else {
          return false;
        }
      }
      return false;
    };
  } };
}
export function ordTree(ordADict) {
  return {
    Eq0: () => /* @__PURE__ */ eqTree(/* @__PURE__ */ ordADict.Eq0()),
    compare: (left) => {
      return (right) => {
        const ordTreeDict = /* @__PURE__ */ ordTree(ordADict);
        if (left.tag === "Leaf" && right.tag === "Leaf") {
          return /* @__PURE__ */ Data_Ord.compare(ordADict)(left._1)(right._1);
        }
        if (left.tag === "Leaf") {
          return "LT";
        }
        if (right.tag === "Leaf") {
          return "GT";
        }
        if (left.tag === "Branch" && right.tag === "Branch") {
          const $scrutinee = /* @__PURE__ */ Data_Ord.compare(ordTreeDict)(left._1)(right._1);
          if ($scrutinee === "EQ") {
            return /* @__PURE__ */ Data_Ord.compare(ordTreeDict)(left._2)(right._2);
          }
          const ordering = $scrutinee;
          return ordering;
        }
        throw $runtime.patternFailure();
      };
    }
  };
}
export const eq1List = { eq1: (eqADict) => /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ eqList(eqADict)) };
export const ord1List = {
  Eq10: () => eq1List,
  compare1: (ordADict) => /* @__PURE__ */ Data_Ord.compare(/* @__PURE__ */ ordList(ordADict))
};
export const eq1Tree = { eq1: (eqADict) => /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ eqTree(eqADict)) };
export const ord1Tree = {
  Eq10: () => eq1Tree,
  compare1: (ordADict) => /* @__PURE__ */ Data_Ord.compare(/* @__PURE__ */ ordTree(ordADict))
};
