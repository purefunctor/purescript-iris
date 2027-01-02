import "../Data.Functor/index.js";
import * as Type_Equality from "../Type.Equality/index.js";
import { arrayMap as Data_Functor_arrayMap } from "../Data.Functor/foreign.js";
export function step(dictionary) {
  return dictionary.step;
}
export function stepArray(typeEqualsAIntDict) {
  return { step: (xs) => (n) => Data_Functor_arrayMap((x) => Type_Equality.proof(typeEqualsAIntDict)((a) => a)(/* @__PURE__ */ Math.imul(Type_Equality.proof(typeEqualsAIntDict)((a$1) => a$1)(x), 3 | 0) + n | 0))(xs) };
}
export function loop(f) {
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
        $argument0 = f($currentArgument0)($currentArgument1);
        $argument1 = $currentArgument1 - (1 | 0) | 0;
        continue;
      }
    };
  };
  return go;
}
export const stepInt = { step: (x) => (n) => /* @__PURE__ */ Math.imul(x, 3 | 0) + n | 0 };
export const advance = stepInt.step;
