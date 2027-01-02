import * as Lookalike from "../Lookalike/index.js";
import * as $foreign from "./foreign.js";
export function composeOrder($boolean) {
  const composeOuter = observe("outer")((value) => value);
  const composeInner = observe("inner")((value$1) => value$1);
  const $result = (composeArgument) => composeOuter(composeInner(composeArgument));
  return $result(observe("argument")(42 | 0));
}
export function partiallyComposedOrder($boolean) {
  const composeOuter = observe("outer")((value) => value);
  const composeInner = observe("inner")((value$1) => value$1);
  const composedFunction = (composeArgument) => {
    return composeOuter(composeInner(composeArgument));
  };
  return composedFunction(observe("argument")(42 | 0));
}
export function flippedComposeOrder($boolean) {
  const composeInner = observe("inner")((value) => value);
  const composeOuter = observe("outer")((value$1) => value$1);
  const $result = (composeArgument) => composeOuter(composeInner(composeArgument));
  return $result(observe("argument")(42 | 0));
}
export function partiallyFlippedComposedOrder($boolean) {
  const composeInner = observe("inner")((value) => value);
  const composeOuter = observe("outer")((value$1) => value$1);
  const composedFunction = (composeArgument) => {
    return composeOuter(composeInner(composeArgument));
  };
  return composedFunction(observe("argument")(42 | 0));
}
export const observe = $foreign["observe"];
export const readTrace = $foreign["readTrace"];
export const composed = (() => {
  const composeOuter = (value) => {
    return value;
  };
  const composeInner = (value$1) => {
    return value$1;
  };
  const $result = (composeArgument) => composeOuter(composeInner(composeArgument));
  return $result(42 | 0);
})();
export const flippedComposed = (() => {
  const composeInner = (value) => {
    return value;
  };
  const composeOuter = (value$1) => {
    return value$1;
  };
  const $result = (composeArgument) => composeOuter(composeInner(composeArgument));
  return $result(42 | 0);
})();
export const lookalikeCompose = Lookalike.compose((value) => value)((value$1) => value$1)(42 | 0);
export const lookalikeComposeFlipped = Lookalike.composeFlipped((value) => value)((value$1) => value$1)(42 | 0);
