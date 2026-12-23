import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Newtype from "../Data.Newtype/index.js";
import * as $runtime from "../runtime.js";
export const A = ($value0) => ({
  tag: "A",
  _1: $value0
});
export const Stop = ($value0) => ({
  tag: "Stop",
  _1: $value0
});
export function eqA(eqADict) {
  return { eq: (left) => {
    return (right) => {
      if (left.tag === "A" && right.tag === "A") {
        const { _1: left0 } = left;
        const { _1: right0 } = right;
        if (/* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ eqB(eqADict))(left0)(right0)) {
          return true;
        } else {
          return false;
        }
      }
      if (left.tag === "Stop" && right.tag === "Stop") {
        const { _1: left0$1 } = left;
        const { _1: right0$1 } = right;
        if (/* @__PURE__ */ Data_Eq.eq(eqADict)(left0$1)(right0$1)) {
          return true;
        } else {
          return false;
        }
      }
      return false;
    };
  } };
}
export function eqB(eqADict) {
  return { eq: (left) => {
    return (right) => {
      const left0 = left;
      const right0 = right;
      if (/* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ eqA(eqADict))(left0)(right0)) {
        return true;
      } else {
        return false;
      }
    };
  } };
}
export function same(a) {
  return (b) => {
    return /* @__PURE__ */ Data_Eq.eq(/* @__PURE__ */ eqA(Data_Eq.eqInt))(a)(/* @__PURE__ */ Data_Newtype.unwrap(newtypeBA)(b));
  };
}
const $lazy_functorA = $runtime.binding("functorA", () => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "A") {
        const { _1: field0 } = value;
        return {
          tag: "A",
          _1: /* @__PURE__ */ Data_Functor.map($lazy_functorB())((element) => $function(element))(field0)
        };
      }
      if (value.tag === "Stop") {
        const { _1: field0$1 } = value;
        return {
          tag: "Stop",
          _1: $function(field0$1)
        };
      }
      throw new Error("Pattern match failure");
    };
  } };
});
const $lazy_functorB = $runtime.binding("functorB", () => {
  return { map: ($function) => {
    return (value) => {
      const field0 = value;
      return /* @__PURE__ */ Data_Functor.map($lazy_functorA())((element) => $function(element))(field0);
    };
  } };
});
export const newtypeBA = { Coercible0: () => ({}) };
export const functorA = $lazy_functorA();
export const functorB = $lazy_functorB();
export const increment = /* @__PURE__ */ Data_Functor.map($lazy_functorA())((section94) => section94 + (1 | 0) | 0);
