import * as $runtime from "../runtime.js";
import * as Data_Show from "../Data.Show/index.js";
export function simple(x) {
  return {
    negated: -x | 0,
    value: x,
    scaled: (y) => /* @__PURE__ */ Math.imul(y, x),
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
    rendered: Data_Show.show(Data_Show.showInt)(x),
    raw: x
  }.rendered;
}
export function discardedOperators(x) {
  return (y) => {
    return {
      quotient: /* @__PURE__ */ $runtime.intDiv(x, y),
      remainder: /* @__PURE__ */ $runtime.intMod(x, y),
      value: x
    }.value;
  };
}
