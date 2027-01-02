import * as Partial_Unsafe from "../Partial.Unsafe/index.js";
function step(dictionary) {
  return dictionary.step;
}
function toggle(b) {
  if (b) {
    return second;
  } else {
    return false;
  }
}
export function choose(x) {
  if (x) {
    return stepBooleanDictStep(true);
  } else {
    return stepBooleanDictStep(false);
  }
}
export const second = Partial_Unsafe.unsafeCrashWith("second");
export const stepBoolean = { step: toggle };
const stepBooleanDictStep = /* @__PURE__ */ step(stepBoolean);
export const first = Partial_Unsafe.unsafeCrashWith("first");
