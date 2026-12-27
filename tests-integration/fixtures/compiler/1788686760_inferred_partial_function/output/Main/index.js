import * as $foreign from "./foreign.js";
import * as $runtime from "../runtime.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export function inferred(partialDict) {
  return (choice) => {
    if (choice.tag === "Just") {
      const { _1: value } = choice;
      return value;
    } else {
      throw $runtime.patternFailure();
    }
  };
}
export function signed(partialDict) {
  return (choice) => /* @__PURE__ */ inferred(partialDict)(choice);
}
export const unsafePartial = $foreign["unsafePartial"];
export const discharged = unsafePartial((partialDict) => /* @__PURE__ */ inferred(partialDict));
