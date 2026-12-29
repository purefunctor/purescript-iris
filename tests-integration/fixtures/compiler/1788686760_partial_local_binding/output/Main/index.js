import * as $runtime from "../runtime.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export function local(partialDict) {
  return (choice) => {
    return ((wrapped) => {
      if (wrapped.tag === "Just") {
        return wrapped._1;
      } else {
        throw $runtime.patternFailure();
      }
    })(choice);
  };
}
