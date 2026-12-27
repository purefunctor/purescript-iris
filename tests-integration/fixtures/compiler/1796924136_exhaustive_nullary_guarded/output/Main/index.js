import * as $runtime from "../runtime.js";
export function inferred(partialDict) {
  if (false) {
    return 1 | 0;
  }
  $runtime.fail();
}
export function partial(partialDict) {
  if (false) {
    return 1 | 0;
  }
  $runtime.fail();
}
export const annotated = (() => {
  if (false) {
    return 1 | 0;
  }
  $runtime.fail();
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
    $runtime.fail();
  }
  const y = $result;
  return y;
})();
