import * as $runtime from "../runtime.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export function fromMaybe($a) {
  return ($maybe) => {
    if ($maybe.tag === "Just") {
      return $maybe._1;
    }
    if ($maybe === "Nothing") {
      return $a;
    }
    throw $runtime.patternFailure();
  };
}
