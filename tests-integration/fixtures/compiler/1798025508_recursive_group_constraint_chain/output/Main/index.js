import * as Data_Show from "../Data.Show/index.js";
export function next(dictionary) {
  return dictionary.next;
}
export function same(value) {
  return ($a) => {
    return value;
  };
}
function $tail_step_first_second_third($state, $argument0, $argument1) {
  while (true) {
    switch ($state) {
      // step
      case 0: {
        const $currentArgument0 = $argument0;
        $argument0 = $currentArgument0;
        $argument1 = same($currentArgument0)($currentArgument0);
        $state = 1;
        continue;
      }
      // first
      case 1: {
        const $currentArgument0$1 = $argument0;
        const $currentArgument1 = $argument1;
        $argument0 = $currentArgument0$1;
        $argument1 = /* @__PURE__ */ next(nextIntBoolean)($currentArgument1);
        $state = 2;
        continue;
      }
      // second
      case 2: {
        const $currentArgument0$2 = $argument0;
        const $currentArgument1$1 = $argument1;
        $argument0 = $currentArgument0$2;
        $argument1 = /* @__PURE__ */ next(nextBooleanString)($currentArgument1$1);
        $state = 3;
        continue;
      }
      // third
      case 3: {
        const $currentArgument0$3 = $argument0;
        const $currentArgument1$2 = $argument1;
        if ($currentArgument0$3 === (0 | 0)) {
          return /* @__PURE__ */ Data_Show.show(Data_Show.showString)($currentArgument1$2);
        } else {
          $argument0 = $currentArgument0$3 - (1 | 0) | 0;
          $argument1 = null;
          $state = 0;
          continue;
        }
      }
    }
  }
}
export function step(count) {
  return $tail_step_first_second_third(0, count, null);
}
export function first(count$1) {
  return (value) => {
    return $tail_step_first_second_third(1, count$1, value);
  };
}
export function second(count$2) {
  return (value$1) => {
    return $tail_step_first_second_third(2, count$2, value$1);
  };
}
export function third(count$3) {
  return (value$2) => {
    return $tail_step_first_second_third(3, count$3, value$2);
  };
}
export const nextIntBoolean = { next: (value) => value > (3 | 0) };
export const nextBooleanString = { next: (value) => value ? "yes" : "no" };
