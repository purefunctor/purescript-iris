import "../Data.Eq/index.js";
import "../Data.Ord/index.js";
import "../Data.Semiring/index.js";
import "../Scan/index.js";
export function search(f) {
  return (limit) => {
    const go = (limit$1) => {
      return (i) => {
        let $argument0 = limit$1;
        let $argument1 = i;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          const condition = $currentArgument1 < $currentArgument0;
          const result = f($currentArgument1);
          if (condition) {
            $argument0 = $currentArgument0;
            $argument1 = $currentArgument1 + (1 | 0) | 0;
            continue;
          } else {
            return result;
          }
        }
      };
    };
    return go(limit)(0 | 0);
  };
}
export function section(f) {
  return semiringIntDictAdd(f(3 | 0));
}
export function compareFrom(f) {
  const left = f(5 | 0);
  return (right) => !(left <= right);
}
export function above(right) {
  return !(1 <= right);
}
export function different(right) {
  return 1 !== right;
}
function semiringIntDictAdd(left) {
  return (right) => {
    return left + right | 0;
  };
}
export const offset = /* @__PURE__ */ semiringIntDictAdd(2147483647 | 0);
