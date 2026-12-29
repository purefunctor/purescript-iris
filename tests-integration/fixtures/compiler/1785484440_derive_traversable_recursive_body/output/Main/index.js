import * as $runtime from "../runtime.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Traversable from "../Data.Traversable/index.js";
export const Leaf = ($value0) => ({
  tag: "Leaf",
  _1: $value0
});
export const Branch = ($value0) => ($value1) => ({
  tag: "Branch",
  _1: $value0,
  _2: $value1
});
export const functorTree = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "Leaf") {
        return {
          tag: "Leaf",
          _1: $function(value._1)
        };
      }
      if (value.tag === "Branch") {
        return {
          tag: "Branch",
          _1: /* @__PURE__ */ Data_Functor.map(functorTree)((element) => $function(element))(value._1),
          _2: /* @__PURE__ */ Data_Functor.map(functorTree)((element$1) => $function(element$1))(value._2)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const foldableTree = /* @__PURE__ */ (() => {
  return {
    foldr: ($function) => {
      return (accumulator) => {
        return (value) => {
          if (value.tag === "Leaf") {
            return $function(value._1)(accumulator);
          }
          if (value.tag === "Branch") {
            return /* @__PURE__ */ Data_Foldable.foldr(foldableTree)((element) => (accumulator$1) => $function(element)(accumulator$1))(/* @__PURE__ */ Data_Foldable.foldr(foldableTree)((element$1) => (accumulator$2) => $function(element$1)(accumulator$2))(accumulator)(value._2))(value._1);
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldl: ($function$1) => {
      return (accumulator$3) => {
        return (value$1) => {
          if (value$1.tag === "Leaf") {
            return $function$1(accumulator$3)(value$1._1);
          }
          if (value$1.tag === "Branch") {
            return /* @__PURE__ */ Data_Foldable.foldl(foldableTree)((accumulator$4) => (element$2) => $function$1(accumulator$4)(element$2))(/* @__PURE__ */ Data_Foldable.foldl(foldableTree)((accumulator$5) => (element$3) => $function$1(accumulator$5)(element$3))(accumulator$3)(value$1._1))(value$1._2);
          }
          throw $runtime.patternFailure();
        };
      };
    },
    foldMap: (monoidMDict) => {
      return ($function$2) => {
        return (value$2) => {
          if (value$2.tag === "Leaf") {
            return $function$2(value$2._1);
          }
          if (value$2.tag === "Branch") {
            return /* @__PURE__ */ Data_Semigroup.append(/* @__PURE__ */ monoidMDict.Semigroup0())(/* @__PURE__ */ Data_Foldable.foldMap(foldableTree)(monoidMDict)((element$4) => $function$2(element$4))(value$2._1))(/* @__PURE__ */ Data_Foldable.foldMap(foldableTree)(monoidMDict)((element$5) => $function$2(element$5))(value$2._2));
          }
          throw $runtime.patternFailure();
        };
      };
    }
  };
})();
export const traversableTree = /* @__PURE__ */ (() => {
  return {
    Functor0: () => functorTree,
    Foldable1: () => foldableTree,
    traverse: (applicativeMDict) => {
      return ($function) => {
        return (value) => {
          const Apply0Dict = /* @__PURE__ */ applicativeMDict.Apply0();
          const Functor0Dict = /* @__PURE__ */ Apply0Dict.Functor0();
          if (value.tag === "Leaf") {
            return /* @__PURE__ */ Data_Functor.map(Functor0Dict)((field0Result) => ({
              tag: "Leaf",
              _1: field0Result
            }))($function(value._1));
          }
          if (value.tag === "Branch") {
            return /* @__PURE__ */ Control_Apply.apply(Apply0Dict)(/* @__PURE__ */ Data_Functor.map(Functor0Dict)((field0Result$1) => (field1Result) => ({
              tag: "Branch",
              _1: field0Result$1,
              _2: field1Result
            }))(/* @__PURE__ */ Data_Traversable.traverse(traversableTree)(applicativeMDict)((element) => $function(element))(value._1)))(/* @__PURE__ */ Data_Traversable.traverse(traversableTree)(applicativeMDict)((element$1) => $function(element$1))(value._2));
          }
          throw $runtime.patternFailure();
        };
      };
    },
    sequence: (applicativeMDict$1) => (value$1) => /* @__PURE__ */ Data_Traversable.traverse(traversableTree)(applicativeMDict$1)((effect0) => effect0)(value$1)
  };
})();
