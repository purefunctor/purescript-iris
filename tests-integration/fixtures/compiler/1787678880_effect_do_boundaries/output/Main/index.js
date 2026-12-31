import * as Control_Bind from "../Control.Bind/index.js";
import "../Effect/index.js";
import { bindE as Effect_bindE } from "../Effect/foreign.js";
import * as $foreign from "./foreign.js";
export function genericBind(bindMDict) {
  return Control_Bind.bind(bindMDict);
}
export function aliased(seed) {
  return Effect_bindE(constructEffect("alias-first")(seed))((value) => constructEffect("alias-second")(value));
}
export const constructEffect = $foreign["constructEffect"];
export const mark = $foreign["mark"];
export const deferredValue = mark("deferred-value")("deferred");
export const deferredEffect = (() => {
  const $action = constructEffect("deferred-action")("ignored");
  return () => {
    $action();
    return constructEffect("deferred-result")(deferredValue)();
  };
})();
