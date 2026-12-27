import * as $foreign from "./foreign.js";
export function composeOrder($boolean) {
  const composeOuter = observe("outer")((value) => value);
  const composeInner = observe("inner")((value$1) => value$1);
  const composeArgument = observe("argument")(42 | 0);
  return /* @__PURE__ */ composeOuter(/* @__PURE__ */ composeInner(composeArgument));
}
export function partiallyComposedOrder($boolean) {
  const composeOuter = observe("outer")((value) => value);
  const composeInner = observe("inner")((value$1) => value$1);
  const composedFunction = (composeArgument) => {
    return /* @__PURE__ */ composeOuter(/* @__PURE__ */ composeInner(composeArgument));
  };
  return composedFunction(observe("argument")(42 | 0));
}
export function flippedComposeOrder($boolean) {
  const composeInner = observe("inner")((value) => value);
  const composeOuter = observe("outer")((value$1) => value$1);
  const composeArgument = observe("argument")(42 | 0);
  return /* @__PURE__ */ composeOuter(/* @__PURE__ */ composeInner(composeArgument));
}
export function partiallyFlippedComposedOrder($boolean) {
  const composeInner = observe("inner")((value) => value);
  const composeOuter = observe("outer")((value$1) => value$1);
  const composedFunction = (composeArgument) => {
    return /* @__PURE__ */ composeOuter(/* @__PURE__ */ composeInner(composeArgument));
  };
  return composedFunction(observe("argument")(42 | 0));
}
export const observe = $foreign["observe"];
export const readTrace = $foreign["readTrace"];
export const composed = 42 | 0;
export const flippedComposed = 42 | 0;
export const lookalikeCompose = 42 | 0;
export const lookalikeComposeFlipped = 42 | 0;
