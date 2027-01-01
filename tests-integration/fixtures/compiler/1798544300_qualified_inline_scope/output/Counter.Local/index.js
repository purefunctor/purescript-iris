export function increment(n) {
  return n + (1 | 0) | 0;
}
export function double(n) {
  return /* @__PURE__ */ Math.imul(n, 2 | 0);
}
export function step(n) {
  return increment(/* @__PURE__ */ Math.imul(n, 2 | 0));
}
