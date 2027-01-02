import * as Data_Functor from "../Data.Functor/index.js";
import * as Type_Equality from "../Type.Equality/index.js";
export function step(dictionary) {
  return dictionary.step;
}
export function stepArray(typeEqualsAIntDict) {
  return { step: (xs) => (n) => Data_Functor.map(Data_Functor.functorArray)((x) => Type_Equality.from(typeEqualsAIntDict)(/* @__PURE__ */ Math.imul(Type_Equality.to(typeEqualsAIntDict)(x), 3 | 0) + n | 0))(xs) };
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
          const acc = $currentArgument0;
          return acc;
        }
        const acc$1 = $currentArgument0;
        const n = $currentArgument1;
        $argument0 = f(acc$1)(n);
        $argument1 = n - (1 | 0) | 0;
        continue;
      }
    };
  };
  return go;
}
export const stepInt = { step: (x) => (n) => /* @__PURE__ */ Math.imul(x, 3 | 0) + n | 0 };
export const advance = /* @__PURE__ */ step(stepInt);
