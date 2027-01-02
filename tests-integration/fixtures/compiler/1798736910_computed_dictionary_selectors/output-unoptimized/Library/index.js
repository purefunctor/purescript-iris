import * as Data_Show from "../Data.Show/index.js";
import * as $foreign from "./foreign.js";
export function format(dictionary) {
  return dictionary.format;
}
export function showTagged(formatADict) {
  return { show: format(formatADict)(7 | 0) };
}
export const observe = $foreign["observe"];
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
export const formatInt = /* @__PURE__ */ (() => {
  return { format: (n) => {
    const tag = observe(n);
    return (value) => showIntDictShow(tag) + showIntDictShow(value);
  } };
})();
