import "../Data.Function.Uncurried/index.js";
import "../Steps/index.js";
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
  const composeInner = /* @__PURE__ */ Type_Equality.to(typeEqualsAIntDict);
  const $result = (composeArgument) => /* @__PURE__ */ increment(/* @__PURE__ */ composeInner(composeArgument));
  const composeInner$1 = /* @__PURE__ */ Type_Equality.to(typeEqualsAIntDict);
  const $result$1 = (composeArgument$1) => /* @__PURE__ */ decrement(/* @__PURE__ */ composeInner$1(composeArgument$1));
  return {
    increase: $result,
    decrease: $result$1
  };
}
export function applyUp(n) {
  return /* @__PURE__ */ increment(n);
}
export function applyDown(n) {
  return /* @__PURE__ */ decrement(n);
}
export function advanceTwice(x) {
  return (((x * (3 | 0) | 0) + (1 | 0) | 0) * (3 | 0) | 0) + (2 | 0) | 0;
}
export function repeated(typeEqualsAIntDict) {
  return (xs) => {
    return (n) => {
      const go = ($a) => {
        return ($int) => {
          let $argument0 = $a;
          let $argument1 = $int;
          while (true) {
            const $currentArgument0 = $argument0;
            const $currentArgument1 = $argument1;
            if ($currentArgument1 === (0 | 0)) {
              return $currentArgument0;
            }
            $argument0 = /* @__PURE__ */ Data_Functor_arrayMap((x) => {
              const proof = typeEqualsAIntDict.proof;
              const $function = proof((a) => a);
              const proof$1 = typeEqualsAIntDict.proof;
              return /* @__PURE__ */ $function((/* @__PURE__ */ proof$1((a$1) => a$1)(x) * (3 | 0) | 0) + $currentArgument1 | 0);
            })($currentArgument0);
            $argument1 = $currentArgument1 - (1 | 0) | 0;
            continue;
          }
        };
      };
      return go(xs)(n);
    };
  };
}
export function once(typeEqualsAIntDict) {
  return (xs) => /* @__PURE__ */ Data_Functor_arrayMap((x) => /* @__PURE__ */ Type_Equality.proof(typeEqualsAIntDict)((a) => a)((/* @__PURE__ */ Type_Equality.proof(typeEqualsAIntDict)((a$1) => a$1)(x) * (3 | 0) | 0) + (3 | 0) | 0))(xs);
}
const adjustIntDict = /* @__PURE__ */ adjustInt(Type_Equality.refl);
export const up = /* @__PURE__ */ increase(adjustIntDict);
export const down = /* @__PURE__ */ decrease(adjustIntDict);
