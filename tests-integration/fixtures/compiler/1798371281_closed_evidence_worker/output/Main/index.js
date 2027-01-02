import * as $runtime from "../runtime.js";
import "../Library/index.js";
export function direct(a) {
  return (b) => {
    return [a, b];
  };
}
export function partial(a) {
  return (y) => [a, y];
}
export function escaped(x) {
  return (y) => {
    return [x, y];
  };
}
function wrap(lacksRDict) {
  return (lacksRDict$1) => {
    return (f) => (n) => (r) => ({
      n: f(n),
      r
    });
  };
}
export function records(f) {
  const n = f(2 | 0);
  const z = f(7 | 0);
  const $result = {
    n: f(n),
    r: { z }
  };
  const n$1 = f(3 | 0);
  const z$1 = f(8 | 0);
  const $result$1 = {
    n: f(n$1),
    r: { z: z$1 }
  };
  return [$result, $result$1];
}
function keep(lacksRDict) {
  return (n) => (r) => ({
    n,
    r
  });
}
export function capture(n) {
  return (r) => ({
    n,
    r
  });
}
function loop(lacksRDict) {
  return ($boolean) => {
    return ($record) => {
      let $argument0 = lacksRDict;
      let $argument1 = $boolean;
      let $argument2 = $record;
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        const $currentArgument2 = $argument2;
        if ($currentArgument1 === true) {
          $argument0 = $currentArgument0;
          $argument1 = false;
          $argument2 = $currentArgument2;
          continue;
        }
        if ($currentArgument1 === false) {
          return $currentArgument2;
        }
        throw $runtime.patternFailure();
      }
    };
  };
}
function forward(lacksRDict) {
  return (n) => (r) => ({
    n,
    r: loop(lacksRDict)(true)(r)
  });
}
export function forwarded(n) {
  return forward({})(n)({ z: n });
}
