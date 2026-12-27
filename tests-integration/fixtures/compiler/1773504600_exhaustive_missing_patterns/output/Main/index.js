import * as $runtime from "../runtime.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export function fromJust(partialDict) {
  return ($maybe) => {
    if ($maybe.tag === "Just") {
      const { _1: x } = $maybe;
      return x;
    } else {
      $runtime.fail();
    }
  };
}
export const test = /* @__PURE__ */ (() => {
  const silent = (partialDict) => {
    return ($maybe) => {
      if ($maybe.tag === "Just") {
        const { _1: x } = $maybe;
        return x;
      } else {
        $runtime.fail();
      }
    };
  };
  const loud = ($maybe$1) => {
    if ($maybe$1 === "Nothing") {
      return 42 | 0;
    } else {
      $runtime.fail();
    }
  };
  return 42 | 0;
})();
