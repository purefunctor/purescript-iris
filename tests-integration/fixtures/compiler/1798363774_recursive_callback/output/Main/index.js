import * as Library from "../Library/index.js";
export function weighted(scale) {
  return (seed) => {
    const seed$1 = Library.observe(seed);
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
            $argument0 = $currentArgument0 + /* @__PURE__ */ Math.imul(scale, $currentArgument1) | 0;
            $argument1 = $currentArgument1 - (1 | 0) | 0;
            continue;
          }
        }
      };
    };
    return go(seed$1);
  };
}
