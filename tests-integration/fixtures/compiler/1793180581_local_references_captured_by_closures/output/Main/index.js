import "../Control.Monad.ST.Internal/index.js";
import "../Data.Functor/index.js";
import "../Data.Unit/index.js";
export function delayedRead(value) {
  return () => {
    let reference = value;
    const readLater = () => {
      return reference;
    };
    const $value = value + (6 | 0) | 0;
    reference = $value;
    return readLater();
  };
}
export function countDown(start) {
  return () => {
    let remaining = start;
    let steps = 0 | 0;
    const $function = (section161) => section161 > (0 | 0);
    while (true) {
      let $condition;
      $condition = $function(remaining);
      if (!$condition) {
        break;
      }
      const section183 = remaining;
      const $value = section183 - (1 | 0) | 0;
      remaining = $value;
      const section200 = steps;
      const $value$1 = section200 + (1 | 0) | 0;
      steps = $value$1;
    }
    return steps;
  };
}
export const closureWrites = /* @__PURE__ */ (() => {
  return () => {
    let reference = 0 | 0;
    const increment = () => {
      const section104 = reference;
      const $value = section104 + (1 | 0) | 0;
      return reference = $value;
    };
    increment();
    increment();
    return reference;
  };
})();
