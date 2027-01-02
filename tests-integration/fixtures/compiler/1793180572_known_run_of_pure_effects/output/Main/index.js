export function performPure(value) {
  return value + (1 | 0) | 0;
}
export function runPure(value) {
  return /* @__PURE__ */ Math.imul(value, 2 | 0);
}
export function runReference(value) {
  let bindValue = value;
  return bindValue;
}
