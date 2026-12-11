export function inferred(partialDict) {
  if (false) {
    return 1 | 0;
  }
  throw new Error("Pattern match failure");
}
export function partial(partialDict) {
  if (false) {
    return 1 | 0;
  }
  throw new Error("Pattern match failure");
}
export const annotated = (() => {
  if (false) {
    return 1 | 0;
  }
  throw new Error("Pattern match failure");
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
    throw new Error("Pattern match failure");
  }
  const y = $result;
  return y;
})();
