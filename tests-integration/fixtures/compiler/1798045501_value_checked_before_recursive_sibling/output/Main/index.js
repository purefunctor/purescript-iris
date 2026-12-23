export function step(n) {
  if (n === (0 | 0)) {
    return total;
  } else {
    return n;
  }
}
export function indirectStep(n) {
  if (n === (0 | 0)) {
    return indirectTotal;
  } else {
    return n;
  }
}
export const total = /* @__PURE__ */ (() => {
  const start = step(0 | 0);
  const loop = (n) => {
    let $argument0 = n;
    while (true) {
      const $currentArgument0 = $argument0;
      if ($currentArgument0 === (0 | 0)) {
        return start;
      } else {
        $argument0 = $currentArgument0 - (1 | 0) | 0;
        continue;
      }
    }
  };
  return loop(3 | 0);
})();
export const indirectTotal = /* @__PURE__ */ (() => {
  const start = indirectStep(0 | 0);
  const loop = (n) => {
    let $argument0 = n;
    while (true) {
      const $currentArgument0 = $argument0;
      if ($currentArgument0 === (0 | 0)) {
        return start;
      } else {
        $argument0 = $currentArgument0 - (1 | 0) | 0;
        continue;
      }
    }
  };
  return loop(3 | 0);
})();
