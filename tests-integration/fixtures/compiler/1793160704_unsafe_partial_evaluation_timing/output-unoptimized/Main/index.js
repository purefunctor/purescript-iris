import * as Partial from "../Partial/index.js";
import * as $foreign from "./foreign.js";
export function tracedValue(value) {
  return traced("after argument")(((partialDict) => traced("inside")(value))({}));
}
export function tracedCrash(value) {
  return ((partialDict) => Partial.crashWith(partialDict)(traced("message")("crashed")))({}) + traced("unreached")(value) | 0;
}
export const traced = $foreign["traced"];
export const tracedFunction = ((partialDict) => traced("function")((value) => traced("body")(value)))({});
