import * as Data_Show from "../Data.Show/index.js";
export function increment(x) {
  return x + (1 | 0) | 0;
}
export function double(x) {
  return /* @__PURE__ */ Math.imul(x, 2 | 0);
}
export function render(showADict) {
  return (x) => (suffix) => Data_Show.show(showADict)(x) + suffix;
}
export function combine(f) {
  return (c) => {
    return (d) => {
      const $scrutinee = c ? f(1 | 0) : f(2 | 0);
      const x = $scrutinee;
      const $scrutinee$1 = d ? f(x) : f(x + (1 | 0) | 0);
      const y = $scrutinee$1;
      return f(/* @__PURE__ */ Math.imul(x, y)) + f(x - y | 0) | 0;
    };
  };
}
