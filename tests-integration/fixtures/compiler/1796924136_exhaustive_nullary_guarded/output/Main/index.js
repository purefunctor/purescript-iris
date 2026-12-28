import * as $runtime from "../runtime.js";
export function inferred(partialDict) {
  if (false) {
    return 1 | 0;
  }
  throw $runtime.patternFailure();
}
export function partial(partialDict) {
  if (false) {
    return 1 | 0;
  }
  throw $runtime.patternFailure();
}
export const annotated = (() => {
  if (false) {
    return 1 | 0;
  }
  throw $runtime.patternFailure();
})();
export const withFallback = /* @__PURE__ */ (() => {
  {
    if (false) {
      return 1 | 0;
    }
  }
  return 2 | 0;
})();
export const localGuarded = (() => {
  let $result;
  $guard: {
    if (false) {
      $result = 1 | 0;
      break $guard;
    }
    throw $runtime.patternFailure();
  }
  const y = $result;
  return y;
})();
