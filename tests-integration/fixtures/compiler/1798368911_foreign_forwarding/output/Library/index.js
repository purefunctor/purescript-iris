import * as $foreign from "./foreign.js";
export function call(x) {
  return implementation(x);
}
export const forward = $foreign["forward"];
export const observe = $foreign["observe"];
const implementation = $foreign["implementation"];
