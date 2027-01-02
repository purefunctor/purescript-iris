import "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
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
  return Data_Ord.greaterThan(Data_Ord.ordNumber)(f(5 | 0));
}
export function above(right) {
  return !(1 <= right);
}
export function different(right) {
  return 1 !== right;
}
const semiringIntDictAdd = /* @__PURE__ */ Data_Semiring.add(Data_Semiring.semiringInt);
export const offset = /* @__PURE__ */ semiringIntDictAdd(2147483647 | 0);
