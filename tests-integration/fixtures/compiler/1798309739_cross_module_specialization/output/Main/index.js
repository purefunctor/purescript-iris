import * as Data_Eq from "../Data.Eq/index.js";
import * as Library from "../Library/index.js";
import { observe as Library_observe } from "../Library/foreign.js";
export const Empty = "Empty";
export const Item = ($value0) => ({
  tag: "Item",
  _1: $value0
});
export function partial(n) {
  const f = Library.capture(n);
  return [f(2 | 0), f(3 | 0)];
}
export function discarded(b) {
  if (b) {
    const arg = Library_observe(-1 | 0);
    return 42 | 0;
  } else {
    return 7 | 0;
  }
}
export function shared(n) {
  return Library.twice({ value: n });
}
export function same(x) {
  return (y) => {
    const tail$1 = /* @__PURE__ */ Data_Eq.eq(eqMiddle)(x.middle)(y.middle);
    const tail = x.last === y.last && tail$1;
    return x.first === y.first && tail;
  };
}
export const eqMiddle = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left === "Empty" && right === "Empty") {
        return true;
      }
      if (left.tag === "Item" && right.tag === "Item") {
        const { _1: left0 } = left;
        const { _1: right0 } = right;
        return left0 === right0;
      }
      return false;
    };
  } };
})();
