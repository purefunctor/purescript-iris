import * as $runtime from "../runtime.js";
export function positive(partialDict) {
  return (value) => {
    if (value > (0 | 0)) {
      return value;
    }
    throw $runtime.patternFailure();
  };
}
export function unsafePositive(value) {
  return /* @__PURE__ */ positive({})(value);
}
export function unsafePositiveApplied(value) {
  return /* @__PURE__ */ positive({})(value);
}
export function unsafeLambda($int) {
  if ($int === (1 | 0)) {
    return 1 | 0;
  } else {
    throw $runtime.patternFailure();
  }
}
export const unsafePositiveFunction = /* @__PURE__ */ positive({});
