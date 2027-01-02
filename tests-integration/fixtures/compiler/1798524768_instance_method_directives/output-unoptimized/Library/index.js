import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
export function combine(dictionary) {
  return dictionary.combine;
}
export function duplicate(dictionary) {
  return dictionary.duplicate;
}
export function combineBox(semiringADict) {
  return {
    combine: (x) => (y) => Data_Semiring.add(semiringADict)(Data_Semiring.mul(semiringADict)(x)(x))(Data_Semiring.mul(semiringADict)(y)(y)),
    duplicate: (x$1) => Data_Semiring.add(semiringADict)(x$1)(x$1)
  };
}
export function count(x) {
  return (y) => {
    let $argument0 = x;
    let $argument1 = y;
    while (true) {
      const $currentArgument0 = $argument0;
      const $currentArgument1 = $argument1;
      if ($currentArgument0 <= (0 | 0)) {
        return $currentArgument1;
      } else {
        $argument0 = $currentArgument0 - (1 | 0) | 0;
        $argument1 = Data_Semigroup.append(semigroupCount)($currentArgument1)(1 | 0);
        continue;
      }
    }
  };
}
export function invoke(dictionary) {
  return dictionary.invoke;
}
export const combineWrapped = /* @__PURE__ */ combineBox(Data_Semiring.semiringInt);
export const combineInt = {
  combine: (x) => (y) => /* @__PURE__ */ Math.imul(x + (1 | 0) | 0, y + (2 | 0) | 0) + /* @__PURE__ */ Math.imul(x, y) | 0,
  duplicate: (x$1) => x$1 + x$1 | 0
};
export const semigroupCount = { append: (x) => (y) => x + y | 0 };
export const monoidCount = {
  Semigroup0: () => semigroupCount,
  mempty: 0 | 0
};
export const combineCount = {
  combine: count,
  duplicate: (x) => count(x)(x)
};
export const combineKeep = {
  combine: (x) => (y) => x + y | 0,
  duplicate: (x$1) => x$1 + x$1 | 0
};
export const invokeCount = { invoke: (n) => (f) => f(n, (/* @__PURE__ */ Math.imul(n, n) + /* @__PURE__ */ Math.imul(n, 3 | 0) | 0) + /* @__PURE__ */ Math.imul(n, 4 | 0) | 0) };
