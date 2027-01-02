import * as Control_Category from "../Control.Category/index.js";
import * as Data_Function from "../Data.Function/index.js";
import "../Data.Semiring/index.js";
import * as Library from "../Library/index.js";
export function wrap(f) {
  return flipped((x) => (y) => f(x - y | 0));
}
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
export const flipped = /* @__PURE__ */ Data_Function.flip(Library.curried);
export const partial = /* @__PURE__ */ flipped((x) => (y) => (x - y | 0) + (1 | 0) | 0);
export const lookup = /* @__PURE__ */ Library.pick([
  10 | 0,
  20 | 0,
  30 | 0
])((section108) => section108 + (1 | 0) | 0);
export const strictElement = Library.pick([10 | 0, Library.observe(20 | 0)])((section131) => section131 + (2 | 0) | 0);
export const strictArgument = (() => {
  const left = Library.observe(30 | 0);
  const $result = (right) => left + right | 0;
  return wrap($result);
})();
export const inertCallbacks = [/* @__PURE__ */ Library.pick([3 | 0])(categoryFunctionDictIdentity), /* @__PURE__ */ Library.pick([4 | 0])(categoryFunctionDictIdentity)];
export const eagerCallbacks = [Library.eager(40 | 0), Library.eager(50 | 0)];
export const inertLength = 2 | 0;
export const eagerLength = eagerCallbacks.length;
