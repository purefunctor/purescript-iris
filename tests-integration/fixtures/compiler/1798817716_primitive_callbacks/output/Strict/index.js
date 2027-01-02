import * as Data_HeytingAlgebra from "../Data.HeytingAlgebra/index.js";
import "../Data.Ord/index.js";
import "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Opaque from "../Opaque/index.js";
export function whenLess(x) {
  return (y) => {
    return (k) => {
      if (Opaque.call((left) => (right) => left < right)(x)(y)) {
        return k(Data_Unit.unit);
      } else {
        return x;
      }
    };
  };
}
export function whenPositive(x) {
  return (y) => {
    return (k) => {
      if (Opaque.call((left) => (right) => left + right | 0)(x)(y) > (0 | 0)) {
        return k(Data_Unit.unit);
      } else {
        return x;
      }
    };
  };
}
export function whenBoth(x) {
  return (y) => {
    return (k) => {
      if (Opaque.call((left) => (right) => left && right)(x)(y)) {
        return k(Data_Unit.unit);
      } else {
        return 7 | 0;
      }
    };
  };
}
export function whenGeneric(heytingAlgebraADict) {
  return (test) => (x) => (f) => (k) => test(Data_HeytingAlgebra.conj(heytingAlgebraADict)(x)(f(Data_Unit.unit))) ? k(Data_Unit.unit) : 7 | 0;
}
export function ordered(heytingAlgebraADict) {
  return (f) => Data_HeytingAlgebra.conj(heytingAlgebraADict)(f(1 | 0))(f(2 | 0));
}
export function run(op) {
  return (x) => {
    return (f) => {
      return op(x)(f(1 | 0));
    };
  };
}
export function orElse(f) {
  const right = f(1 | 0);
  return true;
}
