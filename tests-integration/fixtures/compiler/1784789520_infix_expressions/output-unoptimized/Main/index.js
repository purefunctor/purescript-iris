export function choose(left) {
  return (right) => {
    return left;
  };
}
export function identity(value) {
  return value;
}
export const singleInfix = /* @__PURE__ */ choose(1 | 0)("text");
export const multipleInfix = /* @__PURE__ */ choose(/* @__PURE__ */ choose(1 | 0)("first"))(true);
export const polymorphicHead = /* @__PURE__ */ choose(identity)(1 | 0);
