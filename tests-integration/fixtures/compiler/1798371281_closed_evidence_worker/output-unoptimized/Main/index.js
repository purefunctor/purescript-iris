import * as $runtime from "../runtime.js";
import * as Library from "../Library/index.js";
export function direct(a) {
  return (b) => {
    return Library.pair(Library.markTypeInt)(a)(b);
  };
}
export function partial(a) {
  return Library.pair(Library.markTypeInt)(a);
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
  return [wrap({})({})(f)(f(2 | 0))({ z: f(7 | 0) }), wrap({})({})(f)(f(3 | 0))({ z: f(8 | 0) })];
}
function keep(lacksRDict) {
  return (n) => (r) => ({
    n,
    r
  });
}
export function capture(n) {
  return keep({})(n);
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
          const r = $currentArgument2;
          $argument0 = $currentArgument0;
          $argument1 = false;
          $argument2 = r;
          continue;
        }
        if ($currentArgument1 === false) {
          const r$1 = $currentArgument2;
          return r$1;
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
export const escaped = /* @__PURE__ */ Library.pair(Library.markTypeInt);
