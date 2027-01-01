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
  const loop = (i) => {
    return (n) => {
      let $argument0 = i;
      let $argument1 = n;
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument0 >= limit) {
          return $currentArgument1;
        } else {
          $argument0 = $currentArgument0 + (1 | 0) | 0;
          $argument1 = $currentArgument1 + (1 | 0) | 0;
          continue;
        }
      }
    };
  };
  return loop(0 | 0)(0 | 0);
}
export function guarded(stop) {
  return (limit) => {
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if ($currentArgument0 >= limit) {
            return $currentArgument1;
          } else {
            if (stop($currentArgument0)) {
              return $currentArgument1;
            } else {
              $argument0 = $currentArgument0 + (1 | 0) | 0;
              $argument1 = $currentArgument1 + (1 | 0) | 0;
              continue;
            }
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
  };
}
export function destructured(advance) {
  return (limit) => {
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          const next = advance($currentArgument0);
          if ($currentArgument0 >= limit) {
            return $currentArgument1;
          } else {
            $argument0 = next;
            $argument1 = $currentArgument1 + (1 | 0) | 0;
            continue;
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
  };
}
export function consecutive(keep) {
  return (limit) => {
    return count({
      tag: "Stream",
      _1: (i) => {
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
      }
    });
  };
}
