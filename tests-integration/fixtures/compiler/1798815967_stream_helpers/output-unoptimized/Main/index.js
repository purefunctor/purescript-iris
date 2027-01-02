import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Stream from "../Stream/index.js";
export function advance(next) {
  return (limit) => {
    return Stream.count((i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(Data_Maybe.maybe(i + (1 | 0) | 0)((step) => step + i | 0)(next(i))));
  };
}
export function doubleStep(input) {
  return (limit) => {
    return Stream.count((i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(Stream.twice(input.step)(i)));
  };
}
export function shared(test) {
  return (limit) => {
    return Stream.countWhile({ test })((i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i + (1 | 0) | 0));
  };
}
export function fresh(test) {
  return (limit) => {
    return Stream.count((i) => {
      return (done) => {
        return ($yield) => {
          const ops = {
            test,
            limit
          };
          if (i < limit && ops.test(i)) {
            return $yield(i + (1 | 0) | 0);
          } else {
            return done(Data_Unit.unit);
          }
        };
      };
    });
  };
}
export function guarded(test) {
  return (limit) => {
    return Stream.count((i) => {
      return (done) => {
        return ($yield) => {
          const $scrutinee = { test };
          {
            const ops = $scrutinee;
            if (i < limit) {
              if (ops.test(i)) {
                return $yield(i + (1 | 0) | 0);
              } else {
                return done(Data_Unit.unit);
              }
            }
          }
          return done(Data_Unit.unit);
        };
      };
    });
  };
}
export function fast(ops) {
  return (limit) => {
    return Stream.countWith(true)(ops)((i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i));
  };
}
export function slow(ops) {
  return (limit) => {
    return Stream.countWith(false)(ops)((i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i));
  };
}
export function matched(ops) {
  return (limit) => {
    return Stream.countCase(true)(ops)((i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i));
  };
}
