import * as Data_Show from "../Data.Show/index.js";
export function increment(x) {
  return x + (1 | 0) | 0;
}
export function double(x) {
  return x * (2 | 0) | 0;
}
export function render(showADict) {
  return (x) => (suffix) => /* @__PURE__ */ Data_Show.show(showADict)(x) + suffix;
}
