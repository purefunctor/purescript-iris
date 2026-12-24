import * as Data_Show from "../Data.Show/index.js";
export function element(dictionary) {
  return dictionary.element;
}
export function same(value) {
  return ($a) => {
    return value;
  };
}
function $tail_advance_render($state, $argument0, $argument1) {
  while (true) {
    switch ($state) {
      // advance
      case 0: {
        const $currentArgument0 = $argument0;
        $argument0 = $currentArgument0;
        $argument1 = same([$currentArgument0])([$currentArgument0]);
        $state = 1;
        continue;
      }
      // render
      case 1: {
        const $currentArgument0$1 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument0$1 === (0 | 0)) {
          return /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(/* @__PURE__ */ element(elementArrayIntInt)($currentArgument1));
        } else {
          $argument0 = $currentArgument0$1 - (1 | 0) | 0;
          $argument1 = null;
          $state = 0;
          continue;
        }
      }
    }
  }
}
export function advance(count) {
  return $tail_advance_render(0, count, null);
}
export function render(count$1) {
  return (value) => {
    return $tail_advance_render(1, count$1, value);
  };
}
export const elementArrayIntInt = { element: ($array) => 42 | 0 };
