import * as $runtime from "../runtime.js";
import * as Library from "../Library/index.js";
export function direct(a) {
  return (b) => {
    return [a, b];
  };
}
export function partial(a) {
  return /* @__PURE__ */ Library.$closed0(a);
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
  return [/* @__PURE__ */ wrap({})({})(f)(f(2 | 0))({ z: f(7 | 0) }), /* @__PURE__ */ wrap({})({})(f)(f(3 | 0))({ z: f(8 | 0) })];
}
function keep(lacksRDict) {
  return (n) => (r) => ({
    n,
    r
  });
}
export function capture(n) {
  return /* @__PURE__ */ keep({})(n);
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
    r: /* @__PURE__ */ loop(lacksRDict)(true)(r)
  });
}
export function forwarded(n) {
  return /* @__PURE__ */ forward({})(n)({ z: n });
}
export const escaped = /* @__PURE__ */ Library.pair(Library.markTypeInt);
