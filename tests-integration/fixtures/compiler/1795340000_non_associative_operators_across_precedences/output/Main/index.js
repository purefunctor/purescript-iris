export function equal(left) {
  return (right) => {
    return left;
  };
}
export function tilde(left) {
  return (right) => {
    return left;
  };
}
export const lowerThenHigher = /* @__PURE__ */ (() => {
  const right = 2 | 0;
  return 1 | 0;
})();
export const higherThenLower = ((right) => 1 | 0)(2 | 0);
