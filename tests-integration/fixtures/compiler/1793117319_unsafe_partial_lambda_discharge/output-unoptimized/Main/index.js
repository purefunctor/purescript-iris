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
  return ((partialDict) => positive(partialDict)(value))({});
}
export function unsafePositiveApplied(value) {
  return ((partialDict) => positive(partialDict))({})(value);
}
export const unsafePositiveFunction = /* @__PURE__ */ ((partialDict) => positive(partialDict))({});
export const unsafeLambda = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ ((partialDict) => {
    return ($int) => {
      if ($int === (1 | 0)) {
        return 1 | 0;
      } else {
        throw $runtime.patternFailure();
      }
    };
  })({});
})();
