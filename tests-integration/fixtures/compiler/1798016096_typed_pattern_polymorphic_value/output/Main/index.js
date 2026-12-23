export function identity(value) {
  return value;
}
export function equation($function) {
  return $function("text");
}
export function lambda($function) {
  return $function("text");
}
export const letPattern = /* @__PURE__ */ (() => {
  const $function = identity;
  return $function("text");
})();
export const casePattern = /* @__PURE__ */ (() => {
  const $function = identity;
  return $function("text");
})();
export const guardPattern = (() => {
  const $function = identity;
  return $function("text");
  throw new Error("Pattern match failure");
})();
