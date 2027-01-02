import * as Data_Function_Uncurried from "../Data.Function.Uncurried/index.js";
import * as Steps from "../Steps/index.js";
import * as Type_Equality from "../Type.Equality/index.js";
export function increment(n) {
  return n + (1 | 0) | 0;
}
export function decrement(n) {
  return n - (1 | 0) | 0;
}
export function increase(dictionary) {
  return dictionary.increase;
}
export function decrease(dictionary) {
  return dictionary.decrease;
}
export function adjustInt(typeEqualsAIntDict) {
  const composeInner = Type_Equality.to(typeEqualsAIntDict);
  const $result = (composeArgument) => increment(composeInner(composeArgument));
  const composeInner$1 = Type_Equality.to(typeEqualsAIntDict);
  const $result$1 = (composeArgument$1) => decrement(composeInner$1(composeArgument$1));
  return {
    increase: $result,
    decrease: $result$1
  };
}
export function applyUp(n) {
  return up(n);
}
export function applyDown(n) {
  return down(n);
}
export function advanceTwice(x) {
  return Steps.advance(Steps.advance(x)(1 | 0))(2 | 0);
}
export function repeated(typeEqualsAIntDict) {
  return (xs) => (n) => Steps.loop(Steps.step(Steps.stepArray(typeEqualsAIntDict)))(xs)(n);
}
export function once(typeEqualsAIntDict) {
  return (xs) => Data_Function_Uncurried.mkFn2(Steps.step(Steps.stepArray(typeEqualsAIntDict)))(xs, 3 | 0);
}
const adjustIntDict = adjustInt(Type_Equality.refl);
export const up = /* @__PURE__ */ increase(adjustIntDict);
export const down = /* @__PURE__ */ decrease(adjustIntDict);
