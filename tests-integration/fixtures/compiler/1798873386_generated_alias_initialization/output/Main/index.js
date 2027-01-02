import "../Partial.Unsafe/index.js";
import { _crashWith as Partial__crashWith } from "../Partial/foreign.js";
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
    return second;
  } else {
    return false;
  }
}
export const second = Partial__crashWith("second");
export const first = Partial__crashWith("first");
export const stepBoolean = { step: toggle };
