import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
export function pick(op) {
  return (x) => {
    return (y) => {
      if (op(x)(y)) {
        return x;
      } else {
        return y;
      }
    };
  };
}
export function applyBoth(op) {
  return (x) => {
    return (y) => {
      return op(x)(y);
    };
  };
}
export function different(a) {
  return (b) => {
    return [applyBoth(Data_Eq.notEq(Data_Eq.eqNumber))(a)(b)];
  };
}
export function atLeast(x) {
  return (y) => {
    return applyBoth(Data_Ord.greaterThanOrEq(Data_Ord.ordInt))(x)(y);
  };
}
export function between(f) {
  return (x) => {
    const over = Data_Ord.greaterThan(Data_Ord.ordInt)(f(1 | 0));
    return [over(x), over(3 | 0)];
  };
}
export function extrema(x) {
  return (y) => {
    return [Data_Ord.max(Data_Ord.ordInt)(x)(y), Data_Ord.min(Data_Ord.ordInt)(x)(y)];
  };
}
export const less = (() => {
  const twice = (op) => {
    return (x) => {
      return (y) => {
        return [op(x)(y), op(y)(x)];
      };
    };
  };
  return twice(/* @__PURE__ */ Data_Ord.lessThan(Data_Ord.ordInt))(3 | 0)(7 | 0);
})();
export const equal = /* @__PURE__ */ Data_Eq.eq(Data_Eq.eqInt)(3 | 0);
export const eqAge = Data_Eq.eqInt;
export const ordAge = Data_Ord.ordInt;
export const older = /* @__PURE__ */ pick(/* @__PURE__ */ Data_Ord.greaterThan(ordAge));
export const first = /* @__PURE__ */ pick(/* @__PURE__ */ Data_Ord.lessThanOrEq(Data_Ord.ordString));
export const matches = /* @__PURE__ */ Data_Eq.eq(Data_Eq.eqString)("iris");
export const above = /* @__PURE__ */ Data_Ord.greaterThan(Data_Ord.ordInt)(1 | 0);
