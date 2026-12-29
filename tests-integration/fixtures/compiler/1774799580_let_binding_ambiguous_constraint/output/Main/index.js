import * as $foreign from "./foreign.js";
export const delay = $foreign["delay"];
export const test = /* @__PURE__ */ (() => {
  const $action = delay(42 | 0);
  const implementation = () => {
    $action();
    return delay(42 | 0)();
  };
  return implementation;
})();
