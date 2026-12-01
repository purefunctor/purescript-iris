import * as Data_Show from "../Data.Show/index.js";
export function simple(x) {
  return {
    negated: -x | 0,
    value: x,
    scaled: (y) => y * x | 0,
    listed: [x + (1 | 0) | 0]
  }.value;
}
export function nested(x) {
  return {
    outer: {
      inner: x,
      other: 1 | 0
    },
    flag: true
  }.outer.inner;
}
export function projectedCall(x) {
  return {
    rendered: /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(x),
    raw: x
  }.rendered;
}
