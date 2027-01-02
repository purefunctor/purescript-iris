import * as $runtime from "../runtime.js";
export function safeZero(partialDict) {
  return ($int) => {
    if ($int === (0 | 0)) {
      return 0 | 0;
    } else {
      throw $runtime.patternFailure();
    }
  };
}
export const unsafeZeroLambda = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ ((partialDict) => {
    return ($int) => {
      if ($int === (0 | 0)) {
        return 0 | 0;
      } else {
        throw $runtime.patternFailure();
      }
    };
  })({});
})();
export const unsafeZeroName = /* @__PURE__ */ ((partialDict) => safeZero(partialDict))({});
