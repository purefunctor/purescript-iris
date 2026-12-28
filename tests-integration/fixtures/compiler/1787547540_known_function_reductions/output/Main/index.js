import "../Lookalike/index.js";
import * as $foreign from "./foreign.js";
export function directApplyOrder($boolean) {
  return observe("function")((value) => value)(observe("argument")(42 | 0));
}
export function flippedApplyOrder($boolean) {
  const applyArgument = observe("argument")(42 | 0);
  const applyFunction = observe("function")((value) => value);
  return applyFunction(applyArgument);
}
export const observe = $foreign["observe"];
export const readTrace = $foreign["readTrace"];
export const directApply = 42 | 0;
export const flippedApply = 42 | 0;
export const lookalikeApply = 42 | 0;
