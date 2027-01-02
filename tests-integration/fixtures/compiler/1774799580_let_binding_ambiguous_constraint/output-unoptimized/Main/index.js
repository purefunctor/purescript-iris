import * as $foreign from "./foreign.js";
export const delay = $foreign["delay"];
export const test = (() => {
  const sleep = delay;
  const timeout = 42 | 0;
  const $action = sleep(timeout);
  const implementation = () => {
    $action();
    return delay(timeout)();
  };
  const alias = implementation;
  return alias;
})();
