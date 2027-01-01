import * as $runtime from "../runtime.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Guards from "../Guards/index.js";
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
export function fallthrough(stop) {
  return (next) => {
    return (limit) => {
      return count({
        tag: "Stream",
        _1: (i) => {
          return (done) => {
            return ($yield) => {
              {
                const n = i;
                if (n >= limit) {
                  return done(Data_Unit.unit);
                }
                if (stop(n)) {
                  return done(Data_Unit.unit);
                }
              }
              return $yield(next(i));
            };
          };
        }
      })(0 | 0);
    };
  };
}
export function classify(test) {
  return (read) => {
    return (n) => {
      return Guards.select(test)((section193) => section193 + (7 | 0) | 0)((section200) => section200 - (3 | 0) | 0)(read(n));
    };
  };
}
