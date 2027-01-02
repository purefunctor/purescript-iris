import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
export const End = "End";
export const Link = ($value0) => ($value1) => ({
  tag: "Link",
  _1: $value0,
  _2: $value1
});
export function children(applicativeFDict) {
  return (k) => {
    return (section39) => {
      if (section39 === "End") {
        return Control_Applicative.pure(applicativeFDict)("End");
      }
      if (section39.tag === "Link") {
        return Data_Functor.map(applicativeFDict.Apply0().Functor0())(Link(section39._1))(k(section39._2));
      }
      throw $runtime.patternFailure();
    };
  };
}
export function visit(monadMDict) {
  return (k) => {
    const go = (a) => {
      return children(monadMDict.Applicative0())(Control_Bind.composeKleisliFlipped(monadMDict.Bind1())(k)(go))(a);
    };
    return Control_Bind.composeKleisliFlipped(monadMDict.Bind1())(k)(go);
  };
}
