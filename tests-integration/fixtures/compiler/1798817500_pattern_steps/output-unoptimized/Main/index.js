import * as $runtime from "../runtime.js";
import * as Data_Boolean from "../Data.Boolean/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
const Stream = ($value0) => ({
  tag: "Stream",
  _1: $value0
});
function count($stream) {
  if ($stream.tag === "Stream") {
    const { _1: step } = $stream;
    const loop = (i) => {
      return (n) => {
        return step(i)(($unit) => n)((next) => loop(next)(n + (1 | 0) | 0));
      };
    };
    return loop(0 | 0);
  } else {
    throw $runtime.patternFailure();
  }
}
export function nested(next) {
  return (limit) => {
    const step = (i) => {
      return (done) => {
        return ($yield) => {
          const $scrutinee = {
            bounds: {
              tag: "Tuple",
              _1: limit,
              _2: next(i)
            },
            k: next(i + (1 | 0) | 0)
          };
          if ($scrutinee.bounds.tag === "Tuple") {
            const { _1: end, _2: j } = $scrutinee.bounds;
            const k = $scrutinee.k;
            if (i >= end) {
              return done(Data_Unit.unit);
            } else {
              return $yield(((j + k | 0) - i | 0) - (2 | 0) | 0);
            }
          } else {
            throw $runtime.patternFailure();
          }
        };
      };
    };
    return count({
      tag: "Stream",
      _1: step
    })(0 | 0);
  };
}
export function after(next) {
  return (limit) => {
    return nested(next)(limit) + (1 | 0) | 0;
  };
}
export function guarded(next) {
  return (limit) => {
    const step = (i) => {
      return (done) => {
        return ($yield) => {
          const $scrutinee = {
            tag: "Tuple",
            _1: i,
            _2: next(i)
          };
          if ($scrutinee.tag === "Tuple") {
            const { _1: current, _2: n } = $scrutinee;
            if (current >= limit) {
              return done(Data_Unit.unit);
            }
            const $scrutinee$1 = {
              tag: "Just",
              _1: n
            };
            if ($scrutinee$1.tag === "Just") {
              const { _1: k } = $scrutinee$1;
              return $yield(k);
            }
            if (Data_Boolean.otherwise) {
              return done(Data_Unit.unit);
            }
          }
          throw $runtime.patternFailure();
        };
      };
    };
    return count({
      tag: "Stream",
      _1: step
    })(0 | 0);
  };
}
export function seeded(limit) {
  return count({
    tag: "Stream",
    _1: (i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i + (1 | 0) | 0)
  });
}
export function alias(limit) {
  const less = Data_Ord.lessThan;
  return count({
    tag: "Stream",
    _1: (i) => (done) => ($yield) => less(Data_Ord.ordInt)(i)(limit) ? $yield(i + (1 | 0) | 0) : done(Data_Unit.unit)
  })(0 | 0);
}
