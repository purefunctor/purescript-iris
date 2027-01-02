import * as Data_Unit from "../Data.Unit/index.js";
import * as $foreign from "./foreign.js";
export function localBind($unit) {
  const continuation = makeContinuation(Data_Unit.unit);
  return () => {
    return continuation(Data_Unit.unit)();
  };
}
export const makeContinuation = $foreign["makeContinuation"];
