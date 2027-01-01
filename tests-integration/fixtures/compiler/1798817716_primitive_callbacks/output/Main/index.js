import "../Control.Category/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_HeytingAlgebra from "../Data.HeytingAlgebra/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Override from "../Override/index.js";
import * as Strict from "../Strict/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Opaque from "../Opaque/index.js";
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
  return ((op) => (y) => op(y))(Data_Ord.lessThan(Data_Ord.ordInt))(x);
}
export function andThen(f) {
  return heytingAlgebraBooleanDictConj(false)(f(1 | 0));
}
export function orElse(f) {
  return Data_HeytingAlgebra.disj(Data_HeytingAlgebra.heytingAlgebraBoolean)(true)(f(1 | 0));
}
export function lessLoop(limit) {
  return (i) => {
    let $argument0 = limit;
    let $argument1 = i;
    while (true) {
      const $currentArgument0 = $argument0;
      const $currentArgument1 = $argument1;
      if (Opaque.call((a1) => {
        return (a2) => {
          const $scrutinee = Data_Ord.compare(Data_Ord.ordInt)(a1)(a2);
          if ($scrutinee === "LT") {
            return true;
          }
          return false;
        };
      })($currentArgument1)($currentArgument0)) {
        $argument0 = $currentArgument0;
        $argument1 = $currentArgument1 + (1 | 0) | 0;
        continue;
      } else {
        return $currentArgument1;
      }
    }
  };
}
export function addLoop(limit) {
  return (i) => {
    return Strict.whenPositive(-i | 0)(limit)(($unit) => addLoop(limit)(i + (1 | 0) | 0));
  };
}
export function bothLoop(limit) {
  return (i) => {
    let $argument0 = limit;
    let $argument1 = i;
    while (true) {
      const $currentArgument0 = $argument0;
      const $currentArgument1 = $argument1;
      const x = $currentArgument1 < $currentArgument0;
      if (Opaque.call(Data_HeytingAlgebra.conj(Data_HeytingAlgebra.heytingAlgebraBoolean))(x)(true)) {
        $argument0 = $currentArgument0;
        $argument1 = $currentArgument1 + (1 | 0) | 0;
        continue;
      } else {
        return 7 | 0;
      }
    }
  };
}
export function genericLoop(f) {
  return (limit) => {
    return (i) => {
      let $argument0 = f;
      let $argument1 = limit;
      let $argument2 = i;
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        const $currentArgument2 = $argument2;
        const x = $currentArgument2 < $currentArgument1;
        if (Data_HeytingAlgebra.conj(Data_HeytingAlgebra.heytingAlgebraBoolean)(x)($currentArgument0(Data_Unit.unit))) {
          $argument0 = $currentArgument0;
          $argument1 = $currentArgument1;
          $argument2 = $currentArgument2 + (1 | 0) | 0;
          continue;
        } else {
          return 7 | 0;
        }
      }
    };
  };
}
export function ordered(f) {
  return Data_HeytingAlgebra.conj(Data_HeytingAlgebra.heytingAlgebraBoolean)(f(1 | 0))(f(2 | 0));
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
