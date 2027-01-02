import * as $runtime from "../runtime.js";
import * as Data_Boolean from "../Data.Boolean/index.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export function test1(partialDict) {
  return (section21) => {
    return ((partialDict$1) => {
      if (section21.tag === "Just") {
        if (Data_Boolean.otherwise) {
          return 1 | 0;
        }
      }
      throw $runtime.patternFailure();
    })(partialDict);
  };
}
export function test2(partialDict) {
  return (section38) => {
    return ((partialDict$1) => {
      if (section38 === "Nothing") {
        if (true) {
          return 2 | 0;
        }
      }
      throw $runtime.patternFailure();
    })(partialDict);
  };
}
