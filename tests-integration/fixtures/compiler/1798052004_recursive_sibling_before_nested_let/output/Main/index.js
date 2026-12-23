import * as $runtime from "../runtime.js";
export function step(n) {
  if (n <= (0 | 0)) {
    return total;
  } else {
    return n;
  }
}
export const total = /* @__PURE__ */ (() => {
  const zero = (n) => {
    let $argument0 = n;
    while (true) {
      const $currentArgument0 = $argument0;
      if ($currentArgument0 <= (0 | 0)) {
        return 1 | 0;
      } else {
        $argument0 = $currentArgument0 - (1 | 0) | 0;
        continue;
      }
    }
  };
  let $lazy_outer;
  let $lazy_delayed;
  $lazy_outer = $runtime.binding("outer", () => {
    const one = $lazy_delayed()(1 | 0);
    const loopOne = (n$1) => {
      let $argument0$1 = n$1;
      while (true) {
        const $currentArgument0$1 = $argument0$1;
        if ($currentArgument0$1 <= (0 | 0)) {
          return one;
        } else {
          $argument0$1 = $currentArgument0$1 - (1 | 0) | 0;
          continue;
        }
      }
    };
    const two = step(1 | 0);
    const walkTwo = (n$2) => {
      let $argument0$2 = n$2;
      while (true) {
        const $currentArgument0$2 = $argument0$2;
        if ($currentArgument0$2 <= (0 | 0)) {
          return two;
        } else {
          $argument0$2 = $currentArgument0$2 - (1 | 0) | 0;
          continue;
        }
      }
    };
    return loopOne(1 | 0) + walkTwo(1 | 0) | 0;
  });
  $lazy_delayed = $runtime.binding("delayed", () => {
    return (n$3) => n$3 <= (0 | 0) ? $lazy_outer() : n$3;
  });
  const outer = $lazy_outer();
  const delayed = $lazy_delayed();
  return outer;
})();
