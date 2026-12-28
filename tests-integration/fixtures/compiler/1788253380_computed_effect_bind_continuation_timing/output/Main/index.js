import "../Control.Bind/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import { bindE as Effect_bindE } from "../Effect/foreign.js";
import * as $foreign from "./foreign.js";
export function computedBind($unit) {
  const $value = Data_Unit.unit;
  return /* @__PURE__ */ Effect_bindE(() => {
    return $value;
  })(makeContinuation(Data_Unit.unit));
}
export const makeContinuation = $foreign["makeContinuation"];
