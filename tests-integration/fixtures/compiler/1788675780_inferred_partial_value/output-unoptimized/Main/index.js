import * as $runtime from "../runtime.js";
import * as $foreign from "./foreign.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export function test(partialDict) {
  const $scrutinee = {
    tag: "Just",
    _1: 1 | 0
  };
  if ($scrutinee.tag === "Just") {
    return $scrutinee._1;
  } else {
    throw $runtime.patternFailure();
  }
}
export function consumed(partialDict) {
  return test(partialDict);
}
export const unsafePartial = $foreign["unsafePartial"];
export const discharged = unsafePartial((partialDict) => test(partialDict));
