import * as Type_Equality from "../Type.Equality/index.js";
export function increment(n) {
  return n + (1 | 0) | 0;
}
export function adjust(dictionary) {
  return dictionary.adjust;
}
export function adjustInt(typeEqualsAIntDict) {
  const composeInner = /* @__PURE__ */ Type_Equality.to(typeEqualsAIntDict);
  const $result = (composeArgument) => /* @__PURE__ */ increment(/* @__PURE__ */ composeInner(composeArgument));
  return { adjust: $result };
}
export function twice(n) {
  return /* @__PURE__ */ increment(/* @__PURE__ */ increment(n));
}
const adjustIntDict = /* @__PURE__ */ adjustInt(Type_Equality.refl);
const adjustIntDictAdjust = /* @__PURE__ */ adjust(adjustIntDict);
export const first = adjustIntDictAdjust;
export const second = adjustIntDictAdjust;
