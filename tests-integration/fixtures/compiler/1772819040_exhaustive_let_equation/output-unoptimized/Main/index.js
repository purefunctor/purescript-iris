import * as $runtime from "../runtime.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export const test = (() => {
  const f = ($maybe) => {
    if ($maybe.tag === "Just") {
      return 1 | 0;
    } else {
      throw $runtime.patternFailure();
    }
  };
  return f("Nothing");
})();
export const test2 = (() => {
  const g = ($maybe) => {
    if ($maybe === "Nothing") {
      return 1 | 0;
    } else {
      throw $runtime.patternFailure();
    }
  };
  return g({
    tag: "Just",
    _1: 42 | 0
  });
})();
