import "../Lookalike/index.js";
import * as $foreign from "./foreign.js";
export function composeOrder($boolean) {
  return /* @__PURE__ */ observe("outer")((value) => value)(/* @__PURE__ */ observe("inner")((value$1) => value$1)(observe("argument")(42 | 0)));
}
export function partiallyComposedOrder($boolean) {
  return /* @__PURE__ */ observe("outer")((value) => value)(/* @__PURE__ */ observe("inner")((value$1) => value$1)(observe("argument")(42 | 0)));
}
export function flippedComposeOrder($boolean) {
  const composeInner = observe("inner")((value) => value);
  return /* @__PURE__ */ observe("outer")((value$1) => value$1)(/* @__PURE__ */ composeInner(observe("argument")(42 | 0)));
}
export function partiallyFlippedComposedOrder($boolean) {
  const composeInner = observe("inner")((value) => value);
  return /* @__PURE__ */ observe("outer")((value$1) => value$1)(/* @__PURE__ */ composeInner(observe("argument")(42 | 0)));
}
export const observe = $foreign["observe"];
export const readTrace = $foreign["readTrace"];
export const composed = 42 | 0;
export const flippedComposed = 42 | 0;
export const lookalikeCompose = 42 | 0;
export const lookalikeComposeFlipped = 42 | 0;
