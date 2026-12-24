import * as Data_Show from "../Data.Show/index.js";
export function next(dictionary) {
  return dictionary.next;
}
function $tail_a_b($state, $argument0, $argument1, $argument2) {
  while (true) {
    switch ($state) {
      // a
      case 0: {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        const $currentArgument2 = $argument2;
        if ($currentArgument0 === (0 | 0)) {
          return "end";
        } else {
          $argument0 = $currentArgument0 - (1 | 0) | 0;
          $argument1 = /* @__PURE__ */ next(nextIntBoolean)($currentArgument1);
          $argument2 = /* @__PURE__ */ next(nextStringArrayInt)($currentArgument2);
          $state = 1;
          continue;
        }
      }
      // b
      case 1: {
        const $currentArgument0$1 = $argument0;
        const $currentArgument1$1 = $argument1;
        const $currentArgument2$1 = $argument2;
        if ($currentArgument0$1 === (0 | 0)) {
          return /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(/* @__PURE__ */ next(nextArrayIntInt)($currentArgument2$1));
        } else {
          $argument0 = $currentArgument0$1 - (1 | 0) | 0;
          $argument1 = 1 | 0;
          $argument2 = /* @__PURE__ */ next(nextBooleanString)($currentArgument1$1);
          $state = 0;
          continue;
        }
      }
    }
  }
}
export function a(n) {
  return (x) => {
    return (y) => {
      return $tail_a_b(0, n, x, y);
    };
  };
}
export function b(n$1) {
  return (x$1) => {
    return (y$1) => {
      return $tail_a_b(1, n$1, x$1, y$1);
    };
  };
}
export const nextIntBoolean = { next: (value) => value > (3 | 0) };
export const nextBooleanString = { next: (value) => value ? "yes" : "no" };
export const nextStringArrayInt = { next: ($string) => [3 | 0] };
export const nextArrayIntInt = { next: ($array) => 4 | 0 };
export const result = a(1 | 0)(0 | 0)("s");
