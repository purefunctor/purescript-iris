import "../Data.Boolean/index.js";
import * as $runtime from "../runtime.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export function test1(partialDict) {
  return (section21) => {
    if (section21.tag === "Just") {
      return 1 | 0;
    }
    throw $runtime.patternFailure();
  };
}
export function test2(partialDict) {
  return (section38) => {
    if (section38 === "Nothing") {
      return 2 | 0;
    }
    throw $runtime.patternFailure();
  };
}
