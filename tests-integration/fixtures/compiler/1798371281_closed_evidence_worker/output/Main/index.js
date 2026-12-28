import * as Library from "../Library/index.js";
export function direct(a) {
  return (b) => {
    return /* @__PURE__ */ Library.$closed0(a)(b);
  };
}
export function partial(a) {
  return /* @__PURE__ */ Library.$closed0(a);
}
export const escaped = /* @__PURE__ */ Library.pair(Library.markTypeInt);
