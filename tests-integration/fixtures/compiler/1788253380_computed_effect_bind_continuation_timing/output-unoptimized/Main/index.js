import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as $foreign from "./foreign.js";
export function computedBind($unit) {
  const $function = Control_Bind.bind(Effect.bindEffect);
  return $function(() => {
    return Data_Unit.unit;
  })(makeContinuation(Data_Unit.unit));
}
export const makeContinuation = $foreign["makeContinuation"];
