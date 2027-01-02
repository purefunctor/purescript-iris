import "../Control.Category/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_HeytingAlgebra from "../Data.HeytingAlgebra/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Override from "../Override/index.js";
import "../Strict/index.js";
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
  return [
    !(n <= 0),
    !(0 <= n),
    !(n <= n)
  ];
}
export function partial(x) {
  return (right) => x < right;
}
export function andThen(f) {
  return heytingAlgebraBooleanDictConj(false)(f(1 | 0));
}
export function orElse(f) {
  const right = f(1 | 0);
  return true;
}
export function lessLoop(limit) {
  return (i) => {
    let $argument0 = limit;
    let $argument1 = i;
    while (true) {
      const $currentArgument0 = $argument0;
      const $currentArgument1 = $argument1;
      if (Opaque.call(Data_Ord.lessThan(Data_Ord.ordInt))($currentArgument1)($currentArgument0)) {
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
    let $argument0 = limit;
    let $argument1 = i;
    while (true) {
      const $currentArgument0 = $argument0;
      const $currentArgument1 = $argument1;
      const x = -$currentArgument1 | 0;
      if (Opaque.call(Data_Semiring.add(Data_Semiring.semiringInt))(x)($currentArgument0) > (0 | 0)) {
        $argument0 = $currentArgument0;
        $argument1 = $currentArgument1 + (1 | 0) | 0;
        continue;
      } else {
        return x;
      }
    }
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
        const right = $currentArgument0(Data_Unit.unit);
        const $result = x && right;
        if ($result) {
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
export function total(read) {
  return Data_Foldable.sum(Data_Foldable.foldableArray)(Data_Semiring.semiringInt)([
    read(7 | 0),
    read(2 | 0),
    read(3 | 0)
  ]);
}
const heytingAlgebraBooleanDictConj = /* @__PURE__ */ Data_HeytingAlgebra.conj(Data_HeytingAlgebra.heytingAlgebraBoolean);
export const ascending = [
  true,
  false,
  false
];
export const inclusive = [
  false,
  true,
  true
];
export const eqReverse = Data_Eq.eqInt;
export const ordReverse = {
  Eq0: () => eqReverse,
  compare: (x) => (y) => Data_Ord.compare(Data_Ord.ordInt)(y)(x)
};
export const descending = directions(/* @__PURE__ */ Data_Ord.lessThan(ordReverse))(3 | 0)(7 | 0);
export const overridden = Override.less;
export const both = directions(heytingAlgebraBooleanDictConj)(true)(false);
export const either = [
  true,
  true,
  false
];
export const multiply = Data_Foldable.product(Data_Foldable.foldableArray)(Data_Semiring.semiringInt);
