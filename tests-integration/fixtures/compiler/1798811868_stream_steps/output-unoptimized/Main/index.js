import * as $runtime from "../runtime.js";
import * as Data_Boolean from "../Data.Boolean/index.js";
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
    return loop(0 | 0)(0 | 0);
  } else {
    throw $runtime.patternFailure();
  }
}
export function plain(limit) {
  return count({
    tag: "Stream",
    _1: (i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i + (1 | 0) | 0)
  });
}
export function guarded(stop) {
  return (limit) => {
    const step = (i) => {
      return (done) => {
        return ($yield) => {
          if (i >= limit) {
            return done(Data_Unit.unit);
          }
          if (stop(i)) {
            return done(Data_Unit.unit);
          }
          if (Data_Boolean.otherwise) {
            return $yield(i + (1 | 0) | 0);
          }
          throw $runtime.patternFailure();
        };
      };
    };
    return count({
      tag: "Stream",
      _1: step
    });
  };
}
export function destructured(advance) {
  return (limit) => {
    const step = (i) => {
      return (done) => {
        return ($yield) => {
          const $scrutinee = {
            tag: "Tuple",
            _1: advance(i),
            _2: limit
          };
          if ($scrutinee.tag === "Tuple") {
            if (i >= $scrutinee._2) {
              return done(Data_Unit.unit);
            } else {
              return $yield($scrutinee._1);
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
    });
  };
}
export function consecutive(keep) {
  return (limit) => {
    const step = (i) => {
      return (done) => {
        return ($yield) => {
          if (i < limit) {
            if (keep(i)) {
              return $yield(i + (1 | 0) | 0);
            }
          }
          if (Data_Boolean.otherwise) {
            return done(Data_Unit.unit);
          }
          throw $runtime.patternFailure();
        };
      };
    };
    return count({
      tag: "Stream",
      _1: step
    });
  };
}
