import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
export const Leaf = ($value0) => ({
  tag: "Leaf",
  _1: $value0
});
export const Fork = ($value0) => ($value1) => ({
  tag: "Fork",
  _1: $value0,
  _2: $value1
});
export function fold(functorFDict) {
  return (reduce) => {
    const go = (layer) => {
      const map = functorFDict.map;
      return reduce(map(go)(layer));
    };
    return go;
  };
}
export function difference($treeF) {
  if ($treeF.tag === "Leaf") {
    return $treeF._1;
  }
  if ($treeF.tag === "Fork") {
    return $treeF._1 - $treeF._2 | 0;
  }
  throw $runtime.patternFailure();
}
export const functorTreeF = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "Leaf") {
        return {
          tag: "Leaf",
          _1: value._1
        };
      }
      if (value.tag === "Fork") {
        return {
          tag: "Fork",
          _1: $function(value._1),
          _2: $function(value._2)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const evaluate = /* @__PURE__ */ (() => {
  const go = (layer) => {
    if (layer.tag === "Leaf") {
      return layer._1;
    }
    if (layer.tag === "Fork") {
      return go(layer._1) - go(layer._2) | 0;
    }
    throw $runtime.patternFailure();
  };
  return go;
})();
