import * as $runtime from "../runtime.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export function test(partialDict) {
  return (section15) => {
    return ((partialDict$1) => {
      if (section15.tag === "Just") {
        return 1 | 0;
      }
      throw $runtime.patternFailure();
    })(partialDict);
  };
}
