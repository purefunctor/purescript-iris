import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
import "../Data.Ring/index.js";
import * as $foreign from "./foreign.js";
export const run = $foreign["run"];
export const prepare = $foreign["prepare"];
export const deferred = /* @__PURE__ */ (() => {
  const $argument = /* @__PURE__ */ Data_Function_Uncurried.mkFn2((left) => (right) => left - right | 0);
  return () => {
    return run($argument);
  };
})();
export const strict = (() => {
  const $argument = prepare(5 | 0);
  return () => {
    return run($argument);
  };
})();
