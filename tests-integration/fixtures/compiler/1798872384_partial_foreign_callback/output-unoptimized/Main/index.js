import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
import * as $foreign from "./foreign.js";
export const select = $foreign["select"];
export const partial = /* @__PURE__ */ ((callback) => (arg) => (arg$1) => select(false, callback, arg, arg$1))(($int) => true);
