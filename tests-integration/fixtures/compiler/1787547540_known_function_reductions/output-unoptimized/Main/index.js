import * as Lookalike from "../Lookalike/index.js";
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
export const directApply = /* @__PURE__ */ ((value) => value)(42 | 0);
export const flippedApply = /* @__PURE__ */ ((value) => value)(42 | 0);
export const lookalikeApply = Lookalike.apply((value) => value)(42 | 0);
