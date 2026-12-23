import * as Data_Show from "../Data.Show/index.js";
export function make(n) {
  const ignored = call(n);
  return renderer;
}
export function call(n) {
  return /* @__PURE__ */ make(n).render(Data_Show.showInt)(1 | 0);
}
export function callFirst(n) {
  return /* @__PURE__ */ makeSecond(n).render(Data_Show.showInt)(1 | 0);
}
export function makeSecond(n) {
  const ignored = callFirst(n);
  return renderer;
}
export const renderer = { render: (showADict) => (value) => /* @__PURE__ */ Data_Show.show(showADict)(value) };
