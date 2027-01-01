import * as Data_HeytingAlgebra from "../Data.HeytingAlgebra/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Opaque from "../Opaque/index.js";
export function whenLess(x) {
  return (y) => {
    return (k) => {
      if (Opaque.call(Data_Ord.lessThan(Data_Ord.ordInt))(x)(y)) {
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
      if (Opaque.call(Data_Semiring.add(Data_Semiring.semiringInt))(x)(y) > (0 | 0)) {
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
      if (Opaque.call(Data_HeytingAlgebra.conj(Data_HeytingAlgebra.heytingAlgebraBoolean))(x)(y)) {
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
  return Data_HeytingAlgebra.disj(Data_HeytingAlgebra.heytingAlgebraBoolean)(true)(f(1 | 0));
}
