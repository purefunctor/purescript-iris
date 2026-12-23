import * as $runtime from "../runtime.js";
export function loopsStep(n) {
  if (n === (0 | 0)) {
    return loops;
  } else {
    return n;
  }
}
export function recordsStep(n) {
  if (n === (0 | 0)) {
    return records;
  } else {
    return n;
  }
}
export function levelsStep(n) {
  if (n === (0 | 0)) {
    return levels;
  } else {
    return n;
  }
}
export const loops = /* @__PURE__ */ (() => {
  const one = loopsStep(0 | 0);
  const loopOne = (n) => {
    let $argument0 = n;
    while (true) {
      const $currentArgument0 = $argument0;
      if ($currentArgument0 === (0 | 0)) {
        return one;
      } else {
        $argument0 = $currentArgument0 - (1 | 0) | 0;
        continue;
      }
    }
  };
  const two = loopsStep(1 | 0);
  const loopTwo = (n$1) => {
    let $argument0$1 = n$1;
    while (true) {
      const $currentArgument0$1 = $argument0$1;
      if ($currentArgument0$1 === (0 | 0)) {
        return two;
      } else {
        $argument0$1 = $currentArgument0$1 - (1 | 0) | 0;
        continue;
      }
    }
  };
  return loopOne(1 | 0) + loopTwo(1 | 0) | 0;
})();
export const records = /* @__PURE__ */ (() => {
  let $lazy_first;
  $lazy_first = $runtime.binding("first", () => {
    return {
      run: (n) => n === (0 | 0) ? $lazy_first().seed : n,
      seed: recordsStep(0 | 0)
    };
  });
  const first = $lazy_first();
  let $lazy_second;
  $lazy_second = $runtime.binding("second", () => {
    return {
      run: (n$1) => n$1 === (0 | 0) ? $lazy_second().seed : n$1,
      seed: recordsStep(1 | 0)
    };
  });
  const second = $lazy_second();
  return first.run(0 | 0) + second.run(0 | 0) | 0;
})();
export const levels = /* @__PURE__ */ (() => {
  let $lazy_outer;
  let $lazy_delayed;
  $lazy_outer = $runtime.binding("outer", () => {
    const one = levelsStep(0 | 0);
    const loopOne = (n) => {
      let $argument0 = n;
      while (true) {
        const $currentArgument0 = $argument0;
        if ($currentArgument0 <= (0 | 0)) {
          return one;
        } else {
          $argument0 = $currentArgument0 - (1 | 0) | 0;
          continue;
        }
      }
    };
    const two = $lazy_delayed()(0 | 0);
    const loopTwo = (n$1) => {
      let $argument0$1 = n$1;
      while (true) {
        const $currentArgument0$1 = $argument0$1;
        if ($currentArgument0$1 <= (0 | 0)) {
          return two;
        } else {
          $argument0$1 = $currentArgument0$1 - (1 | 0) | 0;
          continue;
        }
      }
    };
    return loopOne(1 | 0) + loopTwo(1 | 0) | 0;
  });
  $lazy_delayed = $runtime.binding("delayed", () => {
    return (n$2) => n$2 === (0 | 0) ? $lazy_outer() : n$2;
  });
  const outer = $lazy_outer();
  const delayed = $lazy_delayed();
  return outer;
})();
