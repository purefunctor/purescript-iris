import * as $runtime from "../runtime.js";
import "../Control.Applicative/index.js";
import "../Control.Apply/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import "../Data.Functor/index.js";
import "../Data.Identity/index.js";
export const Leaf = ($value0) => ({
  tag: "Leaf",
  _1: $value0
});
export const Fork = ($value0) => ($value1) => ({
  tag: "Fork",
  _1: $value0,
  _2: $value1
});
export function rewriteM(monadMDict) {
  return (k) => {
    const go = (section60) => {
      const Applicative0Dict = monadMDict.Applicative0();
      const Bind1Dict = monadMDict.Bind1();
      const Apply0Dict = Applicative0Dict.Apply0();
      if (section60.tag === "Leaf") {
        return Applicative0Dict.pure({
          tag: "Leaf",
          _1: section60._1
        });
      }
      if (section60.tag === "Fork") {
        return Apply0Dict.apply(Apply0Dict.Functor0().map(Fork)(Bind1Dict.bind(go(section60._1))(k)))(Bind1Dict.bind(go(section60._2))(k));
      }
      throw $runtime.patternFailure();
    };
    return Control_Bind.composeKleisliFlipped(monadMDict.Bind1())(k)(go);
  };
}
export function rewrite(k) {
  const go = (section60) => {
    if (section60.tag === "Leaf") {
      return {
        tag: "Leaf",
        _1: section60._1
      };
    }
    if (section60.tag === "Fork") {
      return {
        tag: "Fork",
        _1: k(go(section60._1)),
        _2: k(go(section60._2))
      };
    }
    throw $runtime.patternFailure();
  };
  return (a) => k(go(a));
}
