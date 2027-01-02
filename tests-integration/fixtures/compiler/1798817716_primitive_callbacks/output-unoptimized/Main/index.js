import * as Control_Category from "../Control.Category/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_HeytingAlgebra from "../Data.HeytingAlgebra/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Override from "../Override/index.js";
import * as Strict from "../Strict/index.js";
export function directions(op) {
  return (x) => {
    return (y) => {
      return [
        op(x)(y),
        op(y)(x),
        op(x)(x)
      ];
    };
  };
}
export function floating(n) {
  return directions(Data_Ord.greaterThan(Data_Ord.ordNumber))(n)(0);
}
export function partial(x) {
  const apply = (op) => {
    return (y) => {
      return op(y);
    };
  };
  return apply(Data_Ord.lessThan(Data_Ord.ordInt))(x);
}
export function andThen(f) {
  return Strict.run(heytingAlgebraBooleanDictConj)(false)(f);
}
export function orElse(f) {
  return Strict.orElse(f);
}
export function lessLoop(limit) {
  return (i) => {
    return Strict.whenLess(i)(limit)(($unit) => lessLoop(limit)(i + (1 | 0) | 0));
  };
}
export function addLoop(limit) {
  return (i) => {
    return Strict.whenPositive(-i | 0)(limit)(($unit) => addLoop(limit)(i + (1 | 0) | 0));
  };
}
export function bothLoop(limit) {
  return (i) => {
    return Strict.whenBoth(i < limit)(true)(($unit) => bothLoop(limit)(i + (1 | 0) | 0));
  };
}
export function genericLoop(f) {
  return (limit) => {
    return (i) => {
      return Strict.whenGeneric(Data_HeytingAlgebra.heytingAlgebraBoolean)(Control_Category.identity(Control_Category.categoryFn))(i < limit)(f)(($unit) => genericLoop(f)(limit)(i + (1 | 0) | 0));
    };
  };
}
export function ordered(f) {
  return Strict.ordered(Data_HeytingAlgebra.heytingAlgebraBoolean)(f);
}
export function total(read) {
  return Data_Foldable.sum(Data_Foldable.foldableArray)(Data_Semiring.semiringInt)([
    read(7 | 0),
    read(2 | 0),
    read(3 | 0)
  ]);
}
const heytingAlgebraBooleanDictConj = /* @__PURE__ */ Data_HeytingAlgebra.conj(Data_HeytingAlgebra.heytingAlgebraBoolean);
export const ascending = directions(/* @__PURE__ */ Data_Ord.lessThan(Data_Ord.ordInt))(3 | 0)(7 | 0);
export const inclusive = directions(/* @__PURE__ */ Data_Ord.greaterThanOrEq(Data_Ord.ordString))("a")("z");
export const eqReverse = Data_Eq.eqInt;
export const ordReverse = {
  Eq0: () => eqReverse,
  compare: (x) => (y) => Data_Ord.compare(Data_Ord.ordInt)(y)(x)
};
export const descending = directions(/* @__PURE__ */ Data_Ord.lessThan(ordReverse))(3 | 0)(7 | 0);
export const overridden = Override.less;
export const both = directions(heytingAlgebraBooleanDictConj)(true)(false);
export const either = directions(/* @__PURE__ */ Data_HeytingAlgebra.disj(Data_HeytingAlgebra.heytingAlgebraBoolean))(false)(true);
export const multiply = Data_Foldable.product(Data_Foldable.foldableArray)(Data_Semiring.semiringInt);
