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
function $tail_isEven_isOdd($state, $argument0) {
  while (true) {
    switch ($state) {
      // isEven
      case 0: {
        const $currentArgument0 = $argument0;
        if ($currentArgument0 === (0 | 0)) {
          return true;
        }
        $argument0 = $currentArgument0 - (1 | 0) | 0;
        $state = 1;
        continue;
      }
      // isOdd
      case 1: {
        const $currentArgument0$1 = $argument0;
        if ($currentArgument0$1 === (0 | 0)) {
          return false;
        }
        $argument0 = $currentArgument0$1 - (1 | 0) | 0;
        $state = 0;
        continue;
      }
    }
  }
}
export function isEven($int) {
  return $tail_isEven_isOdd(0, $int);
}
export function isOdd($int$1) {
  return $tail_isEven_isOdd(1, $int$1);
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
export const guardInt = { guard: (a) => (b) => a === (0 | 0) ? guarded : a + b | 0 };
export const guarded = guard(guardInt)(opaque)(1 | 0);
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
