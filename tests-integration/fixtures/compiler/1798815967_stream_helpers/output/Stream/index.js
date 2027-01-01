import * as $runtime from "../runtime.js";
import "../Data.Unit/index.js";
export function count(step) {
  const loop = (i) => {
    return (n) => {
      return step(i)(($unit) => n)((next) => loop(next)(n + (1 | 0) | 0));
    };
  };
  return loop(0 | 0)(0 | 0);
}
export function twice(f) {
  return (x) => {
    return f(f(x));
  };
}
export function countWhile(ops) {
  return (step) => {
    const loop = (i) => {
      return (n) => {
        if (ops.test(i)) {
          return step(i)(($unit) => n)((next) => loop(next)(n + (1 | 0) | 0));
        } else {
          return n;
        }
      };
    };
    return loop(0 | 0)(0 | 0);
  };
}
export function countWith(fast) {
  return (ops) => {
    return (step) => {
      const loop = (i) => {
        return (n) => {
          return step((fast ? ops.fast : ops.slow)(i))(($unit) => n)((next) => loop(next)(n + (1 | 0) | 0));
        };
      };
      return loop(0 | 0)(0 | 0);
    };
  };
}
export function countCase(fast) {
  return (ops) => {
    return (step) => {
      const loop = (i) => {
        return (n) => {
          let $result;
          $case: {
            if (fast === true) {
              $result = ops.fast;
              break $case;
            }
            if (fast === false) {
              $result = ops.slow;
              break $case;
            }
            throw $runtime.patternFailure();
          }
          return step($result(i))(($unit) => n)((next) => loop(next)(n + (1 | 0) | 0));
        };
      };
      return loop(0 | 0)(0 | 0);
    };
  };
}
