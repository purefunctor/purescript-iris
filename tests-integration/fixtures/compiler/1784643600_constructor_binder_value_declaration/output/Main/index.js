import * as $runtime from "../runtime.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export function fromMaybe($a) {
  return ($maybe) => {
    if ($maybe.tag === "Just") {
      const $default = $a;
      const { _1: value } = $maybe;
      return value;
    }
    if ($maybe === "Nothing") {
      const $default$1 = $a;
      return $default$1;
    }
    throw $runtime.patternFailure();
  };
}
