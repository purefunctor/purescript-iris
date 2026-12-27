export function choose(left) {
  return (right) => {
    return left;
  };
}
export function identity(value) {
  return value;
}
export const singleInfix = 1 | 0;
export const multipleInfix = 1 | 0;
export const polymorphicHead = identity;
