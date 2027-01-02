import * as Data_Bifunctor from "../Data.Bifunctor/index.js";
import * as $foreign from "./foreign.js";
export function prepare(dictionary) {
  return dictionary.prepare;
}
export function ready(dictionary) {
  return dictionary.ready;
}
export function ready1(prepareADict) {
  return { ready: prepare(prepareADict)(5 | 0)(6 | 0) };
}
export const observe = $foreign["observe"];
export const prepareInt = /* @__PURE__ */ (() => {
  return { prepare: (a) => {
    return (b) => {
      const value = observe(a + b | 0);
      return (c) => value - c | 0;
    };
  } };
})();
export const adjust = /* @__PURE__ */ Data_Bifunctor.bimap(Data_Bifunctor.bifunctorTuple)((section111) => section111 + (1 | 0) | 0)((section118) => section118 - (2 | 0) | 0);
export const strict = (() => {
  const value = observe(7 | 0);
  return (c) => value - c | 0;
})();
export const forwarded = ready(ready1(prepareInt));
