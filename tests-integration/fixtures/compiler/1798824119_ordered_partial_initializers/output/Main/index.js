import * as Data_Function from "../Data.Function/index.js";
import "../Data.Semiring/index.js";
import * as Library from "../Library/index.js";
export function wrap(f) {
  return flipped((x) => (y) => f(x - y | 0));
}
export const flipped = /* @__PURE__ */ Data_Function.flip(Library.curried);
export const partial = /* @__PURE__ */ wrap((section81) => section81 + (1 | 0) | 0);
export const lookup = /* @__PURE__ */ Library.pick([
  10 | 0,
  20 | 0,
  30 | 0
])((section102) => section102 + (1 | 0) | 0);
export const strictElement = Library.pick([10 | 0, Library.observe(20 | 0)])((section125) => section125 + (2 | 0) | 0);
export const strictArgument = (() => {
  const left = Library.observe(30 | 0);
  const $result = (right) => left + right | 0;
  return wrap($result);
})();
