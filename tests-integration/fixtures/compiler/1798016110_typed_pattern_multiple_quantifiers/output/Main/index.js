export function choose($int) {
  return (value) => {
    return ($b) => {
      return value;
    };
  };
}
export function constant(value) {
  return ($b) => {
    return value;
  };
}
export const result = /* @__PURE__ */ (() => {
  const $scrutinee = choose(1 | 0);
  const first = $scrutinee;
  return first("ok")(1 | 0);
})();
export const polymorphicValue = /* @__PURE__ */ (() => {
  const first = constant;
  return first(1 | 0)("ignored");
})();
