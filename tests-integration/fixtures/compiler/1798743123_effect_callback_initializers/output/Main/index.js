import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
import * as Data_Ring from "../Data.Ring/index.js";
import * as $foreign from "./foreign.js";
export const run = $foreign["run"];
export const prepare = $foreign["prepare"];
export const deferred = (() => {
  const $argument = Data_Function_Uncurried.mkFn2(Data_Ring.sub(Data_Ring.ringInt));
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
