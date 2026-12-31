import * as $runtime from "../runtime.js";
import "../Data.Ord/index.js";
import * as $foreign from "./foreign.js";
export const Leaf = "Leaf";
export const Node = ($value0) => ($value1) => ($value2) => ({
  tag: "Node",
  _1: $value0,
  _2: $value1,
  _3: $value2
});
export function capture(n) {
  return keep(observe(n));
}
export function keep(a) {
  return ($b) => {
    return a;
  };
}
export function twice(a) {
  return [a, a];
}
export function member(ordADict) {
  return (key) => {
    const go = ($tree) => {
      let $argument0 = $tree;
      while (true) {
        const $currentArgument0 = $argument0;
        if ($currentArgument0 === "Leaf") {
          return false;
        }
        if ($currentArgument0.tag === "Node") {
          const compare = ordADict.compare;
          const $scrutinee = /* @__PURE__ */ compare(key)($currentArgument0._1);
          if ($scrutinee === "GT") {
            $argument0 = $currentArgument0._3;
            continue;
          }
          if ($scrutinee === "LT") {
            $argument0 = $currentArgument0._2;
            continue;
          }
          if ($scrutinee === "EQ") {
            return true;
          }
          throw $runtime.patternFailure();
        }
        throw $runtime.patternFailure();
      }
    };
    return go;
  };
}
const observe = $foreign["observe"];
