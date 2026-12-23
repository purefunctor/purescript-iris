import * as Data_Function from "../Data.Function/index.js";
export function delta(n) {
  if (n > (3 | 0)) {
    return n;
  } else {
    return gamma(n + (1 | 0) | 0);
  }
}
export const gamma = /* @__PURE__ */ (() => {
  const loop = (n) => {
    let $argument0 = n;
    while (true) {
      const $currentArgument0 = $argument0;
      if ($currentArgument0 > (2 | 0)) {
        return $currentArgument0;
      } else {
        $argument0 = $currentArgument0 + (1 | 0) | 0;
        continue;
      }
    }
  };
  const next = Data_Function.const(delta)(loop(0 | 0));
  return next;
})();
