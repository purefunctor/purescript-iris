import "../Data.Function.Uncurried/index.js";
import * as Steps from "../Steps/index.js";
import * as Type_Equality from "../Type.Equality/index.js";
import { arrayMap as Data_Functor_arrayMap } from "../Data.Functor/foreign.js";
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
  const composeInner = Type_Equality.proof(typeEqualsAIntDict)((a) => a);
  const $result = (composeArgument) => increment(composeInner(composeArgument));
  const composeInner$1 = Type_Equality.proof(typeEqualsAIntDict)((a$1) => a$1);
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
  return Steps.advance(/* @__PURE__ */ Math.imul(x, 3 | 0) + (1 | 0) | 0)(2 | 0);
}
export function repeated(typeEqualsAIntDict) {
  return (xs) => (n) => Steps.loop((xs$1) => (n$1) => Data_Functor_arrayMap((x) => Type_Equality.proof(typeEqualsAIntDict)((a) => a)(/* @__PURE__ */ Math.imul(Type_Equality.proof(typeEqualsAIntDict)((a$1) => a$1)(x), 3 | 0) + n$1 | 0))(xs$1))(xs)(n);
}
export function once(typeEqualsAIntDict) {
  return (xs) => Data_Functor_arrayMap((x) => Type_Equality.proof(typeEqualsAIntDict)((a) => a)(/* @__PURE__ */ Math.imul(Type_Equality.proof(typeEqualsAIntDict)((a$1) => a$1)(x), 3 | 0) + (3 | 0) | 0))(xs);
}
const adjustIntDict = adjustInt(Type_Equality.refl);
export const up = /* @__PURE__ */ increase(adjustIntDict);
export const down = /* @__PURE__ */ decrease(adjustIntDict);
