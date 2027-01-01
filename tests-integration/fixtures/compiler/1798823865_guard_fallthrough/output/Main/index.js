import * as $runtime from "../runtime.js";
import "../Data.Unit/index.js";
import "../Guards/index.js";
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
                $argument0 = next($currentArgument0);
                $argument1 = $currentArgument1 + (1 | 0) | 0;
                continue;
              }
            }
          }
        };
      };
      return loop(0 | 0)(0 | 0);
    };
  };
}
export function classify(test) {
  return (read) => {
    return (n) => {
      const input = read(n);
      if (test(input)) {
        return input + (7 | 0) | 0;
      } else {
        return input - (3 | 0) | 0;
      }
    };
  };
}
