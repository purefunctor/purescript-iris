import "../Data.Semiring/index.js";
import "../Lib/index.js";
export function split(read) {
  const q = read(1 | 0) - read(2 | 0) | 0;
  return q + q | 0;
}
export const run = /* @__PURE__ */ (() => {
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
          $argument0 = (((($currentArgument0 + (1 | 0) | 0) + /* @__PURE__ */ Math.imul($currentArgument0, 2 | 0) | 0) + /* @__PURE__ */ Math.imul($currentArgument0, 3 | 0) | 0) + /* @__PURE__ */ Math.imul($currentArgument0, 4 | 0) | 0) + /* @__PURE__ */ Math.imul($currentArgument0, 5 | 0) | 0;
          $argument1 = $currentArgument1 - (1 | 0) | 0;
          continue;
        }
      }
    };
  };
  return /* @__PURE__ */ go(3 | 0);
})();
