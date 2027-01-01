import * as $runtime from "../runtime.js";
import "../Data.Maybe/index.js";
import "../Data.Unit/index.js";
import "../Stream/index.js";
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
    const ops = { test };
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if (ops.test($currentArgument0)) {
            if ($currentArgument0 >= limit) {
              return $currentArgument1;
            } else {
              $argument0 = $currentArgument0 + (1 | 0) | 0;
              $argument1 = $currentArgument1 + (1 | 0) | 0;
              continue;
            }
          } else {
            return $currentArgument1;
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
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
          if ($currentArgument0 < limit && {
            test,
            limit
          }.test($currentArgument0)) {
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
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if ($currentArgument0 < limit) {
            if ({ test }.test($currentArgument0)) {
              $argument0 = $currentArgument0 + (1 | 0) | 0;
              $argument1 = $currentArgument1 + (1 | 0) | 0;
              continue;
            } else {
              return $currentArgument1;
            }
          } else {
            return $currentArgument1;
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
  };
}
export function fast(ops) {
  return (limit) => {
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          const callback = ops.fast;
          const i$1 = callback($currentArgument0);
          if (i$1 >= limit) {
            return $currentArgument1;
          } else {
            $argument0 = i$1;
            $argument1 = $currentArgument1 + (1 | 0) | 0;
            continue;
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
  };
}
export function slow(ops) {
  return (limit) => {
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          const callback = ops.slow;
          const i$1 = callback($currentArgument0);
          if (i$1 >= limit) {
            return $currentArgument1;
          } else {
            $argument0 = i$1;
            $argument1 = $currentArgument1 + (1 | 0) | 0;
            continue;
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
  };
}
export function matched(ops) {
  return (limit) => {
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          const callback = ops.fast;
          const i$1 = callback($currentArgument0);
          if (i$1 >= limit) {
            return $currentArgument1;
          } else {
            $argument0 = i$1;
            $argument1 = $currentArgument1 + (1 | 0) | 0;
            continue;
          }
        }
      };
    };
    return loop(0 | 0)(0 | 0);
  };
}
