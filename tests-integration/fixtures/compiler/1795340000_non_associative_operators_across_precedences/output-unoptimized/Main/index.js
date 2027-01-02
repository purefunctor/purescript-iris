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
export const lowerThenHigher = /* @__PURE__ */ equal(1 | 0)(/* @__PURE__ */ tilde(2 | 0)(3 | 0));
export const higherThenLower = /* @__PURE__ */ equal(/* @__PURE__ */ tilde(1 | 0)(2 | 0))(3 | 0);
