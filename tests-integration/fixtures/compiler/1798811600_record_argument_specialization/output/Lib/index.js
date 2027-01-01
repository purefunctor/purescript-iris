import * as Data_Semiring from "../Data.Semiring/index.js";
export function twice(row) {
  return row.q + row.q | 0;
}
export function plus(semiringADict) {
  return (a) => (b) => Data_Semiring.add(semiringADict)(a)(b);
}
export function iterate(step) {
  return (config) => {
    const go = (acc) => {
      return (n) => {
        let $argument0 = acc;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if ($currentArgument1 === (0 | 0)) {
            return $currentArgument0;
          } else {
            $argument0 = (((step($currentArgument0) + /* @__PURE__ */ Math.imul($currentArgument0, 2 | 0) | 0) + /* @__PURE__ */ Math.imul($currentArgument0, 3 | 0) | 0) + /* @__PURE__ */ Math.imul($currentArgument0, 4 | 0) | 0) + /* @__PURE__ */ Math.imul($currentArgument0, 5 | 0) | 0;
            $argument1 = $currentArgument1 - (1 | 0) | 0;
            continue;
          }
        }
      };
    };
    return go(config.seed);
  };
}
