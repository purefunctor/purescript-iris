import * as Type_Equality from "../Type.Equality/index.js";
export function increment(n) {
  return n + (1 | 0) | 0;
}
export function adjust(dictionary) {
  return dictionary.adjust;
}
export function adjustInt(typeEqualsAIntDict) {
  const composeInner = typeEqualsAIntDict.proof((a) => a);
  const $result = (composeArgument) => increment(composeInner(composeArgument));
  return { adjust: $result };
}
export function twice(n) {
  return first(second(n));
}
const adjustIntDict = /* @__PURE__ */ adjustInt(Type_Equality.refl);
const adjustIntDictAdjust = /* @__PURE__ */ adjust(adjustIntDict);
export const first = adjustIntDictAdjust;
export const second = adjustIntDictAdjust;
