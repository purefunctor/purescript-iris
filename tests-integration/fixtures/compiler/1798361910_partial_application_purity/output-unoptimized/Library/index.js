import * as $foreign from "./foreign.js";
export function pair(x) {
  return (y) => {
    return [x, y];
  };
}
export const observe = $foreign["observe"];
export const collect = $foreign["collect"];
