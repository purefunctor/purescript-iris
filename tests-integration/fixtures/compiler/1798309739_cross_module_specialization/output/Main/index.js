import * as $runtime from "../runtime.js";
import * as Data_Boolean from "../Data.Boolean/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Library from "../Library/index.js";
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
    return Library.keep(42 | 0)(Library.capture(-1 | 0)(0 | 0));
  }
  if (Data_Boolean.otherwise) {
    return 7 | 0;
  }
  throw $runtime.patternFailure();
}
export function shared(n) {
  return Library.twice({ value: n });
}
export function captured(n) {
  return Library.keep({ value: n });
}
export function same(x) {
  return (y) => {
    return /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ Data_Eq.eqRec({})(/* @__PURE__ */ Data_Eq.eqRowCons(/* @__PURE__ */ Data_Eq.eqRowCons(/* @__PURE__ */ Data_Eq.eqRowCons(Data_Eq.eqRowNil)({})({ reflectSymbol: ($proxy) => "middle" })(/* @__PURE__ */ Data_Maybe.eqMaybe(eqMiddle)))({})({ reflectSymbol: ($proxy) => "last" })(Data_Eq.eqString))({})({ reflectSymbol: ($proxy) => "first" })(Data_Eq.eqInt)))(x)(y);
  };
}
export function four(f) {
  return (i) => {
    return f(f(f(f(i))));
  };
}
export function large(n) {
  const sixteen = four(four((i) => Library.capture(i)(0 | 0) + (1 | 0) | 0));
  const run = four(four(four(sixteen)));
  const seed = Library.capture(n);
  return [
    run(seed(3 | 0)),
    run(seed(4 | 0) + (1 | 0) | 0),
    run(seed(5 | 0) + (2 | 0) | 0),
    run(seed(6 | 0) + (3 | 0) | 0)
  ];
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
        if (left0 === right0) {
          return true;
        } else {
          return false;
        }
      }
      return false;
    };
  } };
})();
