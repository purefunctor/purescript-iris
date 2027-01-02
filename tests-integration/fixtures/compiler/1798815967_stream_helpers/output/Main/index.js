import * as Data_Maybe from "../Data.Maybe/index.js";
import "../Data.Unit/index.js";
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
            $argument0 = Data_Maybe.maybe($currentArgument0 + (1 | 0) | 0)((step) => step + $currentArgument0 | 0)(next($currentArgument0));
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
            $argument0 = Stream.twice(input.step)($currentArgument0);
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
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if (test($currentArgument0)) {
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
    const loop = (i) => {
      return (n) => {
        let $argument0 = i;
        let $argument1 = n;
        while (true) {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if ($currentArgument0 < limit) {
            if (test($currentArgument0)) {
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
          const i$1 = ops.fast($currentArgument0);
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
          const i$1 = ops.slow($currentArgument0);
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
          const i$1 = ops.fast($currentArgument0);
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
