import "../Lookalike/index.js";
import * as $foreign from "./foreign.js";
export function composeOrder($boolean) {
  return observe("outer")((value) => value)(observe("inner")((value$1) => value$1)(observe("argument")(42 | 0)));
}
export function partiallyComposedOrder($boolean) {
  return observe("outer")((value) => value)(observe("inner")((value$1) => value$1)(observe("argument")(42 | 0)));
}
export function flippedComposeOrder($boolean) {
  const composeInner = observe("inner")((value) => value);
  return observe("outer")((value$1) => value$1)(composeInner(observe("argument")(42 | 0)));
}
export function partiallyFlippedComposedOrder($boolean) {
  const composeInner = observe("inner")((value) => value);
  return observe("outer")((value$1) => value$1)(composeInner(observe("argument")(42 | 0)));
}
export const observe = $foreign["observe"];
export const readTrace = $foreign["readTrace"];
export const composed = 42 | 0;
export const flippedComposed = 42 | 0;
export const lookalikeCompose = 42 | 0;
export const lookalikeComposeFlipped = 42 | 0;
