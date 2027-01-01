import * as $runtime from "../runtime.js";
import "../Data.Maybe/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Stream from "../Stream/index.js";
export function advance(next) {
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
            const $b = $currentArgument0 + (1 | 0) | 0;
            let $result;
            const $scrutinee = next($currentArgument0);
            $case: {
              if ($scrutinee === "Nothing") {
                $result = $b;
                break $case;
              }
              if ($scrutinee.tag === "Just") {
                $result = $scrutinee._1 + $currentArgument0 | 0;
                break $case;
              }
              throw $runtime.patternFailure();
            }
            $argument0 = $result;
            $argument1 = $currentArgument1 + (1 | 0) | 0;
            continue;
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
  };
}
export function doubleStep(input) {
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
            const f = input.step;
            $argument0 = f(f($currentArgument0));
            $argument1 = $currentArgument1 + (1 | 0) | 0;
            continue;
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
  };
}
export function shared(test) {
  return (limit) => {
    return Stream.countWhile({ test })((i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i + (1 | 0) | 0));
  };
}
export function fresh(test) {
  return (limit) => {
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if ($currentArgument0 < limit && test($currentArgument0)) {
            $argument0 = $currentArgument0 + (1 | 0) | 0;
            $argument1 = $currentArgument1 + (1 | 0) | 0;
            continue;
          } else {
            return $currentArgument1;
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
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
