import * as Library from "../Library/index.js";
export function direct(a) {
  return (b) => {
    return [a, b];
  };
}
export function partial(a) {
  return /* @__PURE__ */ Library.$closed0(a);
}
function wrap(f, n, r) {
  return {
    n: f(n),
    r
  };
}
export function records(f) {
  return [/* @__PURE__ */ wrap(f, f(2 | 0), { z: f(7 | 0) }), /* @__PURE__ */ wrap(f, f(3 | 0), { z: f(8 | 0) })];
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
export const escaped = /* @__PURE__ */ Library.pair(Library.markTypeInt);
