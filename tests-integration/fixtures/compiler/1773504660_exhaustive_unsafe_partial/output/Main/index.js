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
export function unsafeZeroLambda($int) {
  if ($int === (0 | 0)) {
    return 0 | 0;
  } else {
    throw $runtime.patternFailure();
  }
}
export const unsafeZeroName = /* @__PURE__ */ safeZero({});
