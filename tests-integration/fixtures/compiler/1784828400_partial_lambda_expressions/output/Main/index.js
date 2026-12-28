import * as $runtime from "../runtime.js";
export const Nothing = "Nothing";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export function checked(partialDict) {
  return ($maybe) => {
    if ($maybe.tag === "Just") {
      const { _1: value } = $maybe;
      return value;
    } else {
      throw $runtime.patternFailure();
    }
  };
}
export function inferred(partialDict) {
  return ($maybe) => {
    if ($maybe.tag === "Just") {
      const { _1: value } = $maybe;
      return value;
    } else {
      throw $runtime.patternFailure();
    }
  };
}
