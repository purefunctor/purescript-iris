import * as $runtime from "../runtime.js";
import "../Data.Show/index.js";
import "../Partial/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import { _crashWith as Partial__crashWith } from "../Partial/foreign.js";
export function positive(partialDict) {
  return (value) => {
    if (value > (0 | 0)) {
      return value;
    }
    throw $runtime.patternFailure();
  };
}
export function unusedDictionary(value) {
  return value + (1 | 0) | 0;
}
export function forwardedDictionary(value) {
  return positive({})(value);
}
export function forwardedCrash(value) {
  return Partial__crashWith("crashed with " + Data_Show_showIntImpl(value));
}
export function extraArguments(right) {
  return (10 | 0) + right | 0;
}
