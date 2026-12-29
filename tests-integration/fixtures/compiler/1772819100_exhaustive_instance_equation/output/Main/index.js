import * as $runtime from "../runtime.js";
export function c(dictionary) {
  return dictionary.c;
}
export const cBool = /* @__PURE__ */ (() => {
  return { c: ($boolean) => {
    if ($boolean === true) {
      return 1 | 0;
    } else {
      throw $runtime.patternFailure();
    }
  } };
})();
