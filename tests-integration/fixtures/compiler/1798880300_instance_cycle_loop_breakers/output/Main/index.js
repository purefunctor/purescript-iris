import * as $runtime from "../runtime.js";
import { rangeImpl as Data_Array_rangeImpl } from "../Data.Array/foreign.js";
export function check(dictionary) {
  return dictionary.check;
}
export function guard(dictionary) {
  return dictionary.guard;
}
export function left(dictionary) {
  return dictionary.left;
}
export function right(dictionary) {
  return dictionary.right;
}
export function seed(dictionary) {
  return dictionary.seed;
}
export function step(dictionary) {
  return dictionary.step;
}
export function isEven($int) {
  if ($int === (0 | 0)) {
    return true;
  }
  const n = $int;
  return isOdd(n - (1 | 0) | 0);
}
export function isOdd($int) {
  if ($int === (0 | 0)) {
    return false;
  }
  const n = $int;
  return isEven(n - (1 | 0) | 0);
}
export function even(dictionary) {
  return dictionary.even;
}
export function odd(dictionary) {
  return dictionary.odd;
}
export function count(dictionary) {
  return dictionary.count;
}
const $lazy_seedInt = $runtime.binding("seedInt", () => {
  return { seed: opaque === (0 | 0) ? seed($lazy_seedInt()) : opaque + (1 | 0) | 0 };
});
export const opaque = Data_Array_rangeImpl(1 | 0, 3 | 0).length;
export const testInt = /* @__PURE__ */ (() => {
  return { check: ($int) => {
    if ($int === (0 | 0)) {
      return direct;
    }
    return 19 | 0;
  } };
})();
export const direct = check(testInt)(5 | 0);
export const guarded = (() => {
  throw new Error("Top-level value initializer cycle");
})();
export const guardInt = { guard: (a) => (b) => a === (0 | 0) ? guarded : a + b | 0 };
export const bothInt = {
  left: (a) => (b) => a === (0 | 0) ? initialRight : a + b | 0,
  right: (a$1) => (b$1) => a$1 === (0 | 0) ? initialLeft : /* @__PURE__ */ Math.imul(a$1, b$1)
};
export const initialLeft = left(bothInt)(opaque)(1 | 0);
export const initialRight = right(bothInt)(opaque)(5 | 0);
export const seedInt = $lazy_seedInt();
export const stepInt = { step: (a) => (b) => a === (0 | 0) ? seed($lazy_seedInt()) : a + b | 0 };
export const parityInt = {
  even: isEven,
  odd: isOdd
};
export const countCounter = /* @__PURE__ */ (() => {
  return { count: ($counter) => {
    if ($counter === (0 | 0)) {
      return total;
    }
    const n = $counter;
    return n;
  } };
})();
export const total = count(countCounter)(3 | 0) + count(countCounter)(4 | 0) | 0;
