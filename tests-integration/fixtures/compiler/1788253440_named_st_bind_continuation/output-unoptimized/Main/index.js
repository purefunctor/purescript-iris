import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function namedContinuation($unit) {
  return () => {
    return 42 | 0;
  };
}
export function namedBind($unit) {
  return () => {
    return namedContinuation(Data_Unit.unit)();
  };
}
export function runNamedBind($unit) {
  return namedBind(Data_Unit.unit)();
}
