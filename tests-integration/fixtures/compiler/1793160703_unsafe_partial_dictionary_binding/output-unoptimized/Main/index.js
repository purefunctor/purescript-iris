import * as $runtime from "../runtime.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Partial from "../Partial/index.js";
export function positive(partialDict) {
  return (value) => {
    if (value > (0 | 0)) {
      return value;
    }
    throw $runtime.patternFailure();
  };
}
export function unusedDictionary(value) {
  return ((partialDict) => value + (1 | 0) | 0)({});
}
export function forwardedDictionary(value) {
  return ((partialDict) => positive(partialDict)(value))({});
}
export function forwardedCrash(value) {
  return ((partialDict) => Partial.crashWith(partialDict)("crashed with " + Data_Show.show(Data_Show.showInt)(value)))({});
}
export const extraArguments = /* @__PURE__ */ ((partialDict) => (left) => (right) => positive(partialDict)(left) + right | 0)({})(10 | 0);
