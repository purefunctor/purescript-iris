import "../Data.Show/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $foreign from "./foreign.js";
export function format(dictionary) {
  return dictionary.format;
}
export function showTagged(formatADict) {
  return { show: format(formatADict)(7 | 0) };
}
export const observe = $foreign["observe"];
export const formatInt = /* @__PURE__ */ (() => {
  return { format: (n) => {
    const tag = observe(n);
    return (value) => Data_Show_showIntImpl(tag) + Data_Show_showIntImpl(value);
  } };
})();
