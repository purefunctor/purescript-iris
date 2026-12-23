export function delta(n) {
  if (n > (3 | 0)) {
    return n;
  } else {
    return gamma(n + (1 | 0) | 0);
  }
}
export const gamma = /* @__PURE__ */ (() => {
  const $tail_odd_even = ($state, $argument0) => {
    while (true) {
      switch ($state) {
        // odd
        case 0: {
          const $currentArgument0 = $argument0;
          if ($currentArgument0 > (100 | 0)) {
            return $currentArgument0;
          } else {
            $argument0 = $currentArgument0 + (1 | 0) | 0;
            $state = 1;
            continue;
          }
        }
        // even
        case 1: {
          const $currentArgument0$1 = $argument0;
          $argument0 = $currentArgument0$1;
          $state = 0;
          continue;
        }
      }
    }
  };
  const odd = (n) => {
    return $tail_odd_even(0, n);
  };
  const even = (n$1) => {
    return $tail_odd_even(1, n$1);
  };
  const advance = delta;
  return advance;
})();
