import * as $runtime from "../runtime.js";
export const A = "A";
export const B = "B";
export function walk(dictionary) {
  return dictionary.walk;
}
function $const(a) {
  return ($b) => {
    return a;
  };
}
export function hasA(walkADict) {
  return { getService: ($environment) => "A" };
}
export function hasB(walkADict) {
  return { getService: ($environment) => "B" };
}
export function need(hasBundleABServicesDict) {
  return ($environment) => 1 | 0;
}
function $with($function) {
  return 1 | 0;
}
const $lazy_walkA = $runtime.binding("walkA", () => {
  return { walk: $const(($a) => 1 | 0)($with(/* @__PURE__ */ need({
    service0: /* @__PURE__ */ hasA($lazy_walkA()),
    service1: /* @__PURE__ */ hasB($lazy_walkA())
  }))) };
});
export const walkA = $lazy_walkA();
export { $const as "const" };
export { $with as "with" };
