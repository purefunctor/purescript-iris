import "../Data.Show/index.js";
import "../Partial/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import { _crashWith as Partial__crashWith } from "../Partial/foreign.js";
import * as $runtime from "../runtime.js";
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
  return /* @__PURE__ */ positive({})(value);
}
export function forwardedCrash(value) {
  return /* @__PURE__ */ Partial__crashWith("crashed with " + /* @__PURE__ */ Data_Show_showIntImpl(value));
}
export const extraArguments = /* @__PURE__ */ ((left) => (right) => /* @__PURE__ */ positive({})(left) + right | 0)(10 | 0);
