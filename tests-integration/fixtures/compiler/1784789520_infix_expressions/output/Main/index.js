export function choose(left) {
  return (right) => {
    return left;
  };
}
export function identity(value) {
  return value;
}
export const singleInfix = 1 | 0;
export const multipleInfix = ((right) => 1 | 0)("first");
export const polymorphicHead = identity;
