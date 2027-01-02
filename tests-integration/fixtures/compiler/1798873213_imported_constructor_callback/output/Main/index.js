import * as $runtime from "../runtime.js";
import "../Chain/index.js";
import "../Data.Identity/index.js";
export function rewrite(k) {
  const go = (a) => {
    if (a === "End") {
      return "End";
    }
    if (a.tag === "Link") {
      return {
        tag: "Link",
        _1: a._1,
        _2: k(go(a._2))
      };
    }
    throw $runtime.patternFailure();
  };
  return (a$1) => k(go(a$1));
}
