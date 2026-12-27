export function add(x) {
  return (y) => {
    return x;
  };
}
export function sub(x) {
  return (y) => {
    return x;
  };
}
export function mul(x) {
  return (y) => {
    return x;
  };
}
function $const(x) {
  return (y) => {
    return x;
  };
}
export function apply(f) {
  return (x) => {
    return f(x);
  };
}
export function chain(g) {
  return (f) => {
    return (x) => {
      return g(f(x));
    };
  };
}
export function curry(f) {
  return (x) => {
    return (y) => {
      return f(x)(y);
    };
  };
}
export function test7(y) {
  return 1 | 0;
}
function test7_(y) {
  return 1 | 0;
}
export const test1 = 1 | 0;
const test1_ = 1 | 0;
export const test2 = ((y) => 1 | 0)(2 | 0);
const test2_ = ((y) => 1 | 0)(2 | 0);
export const test3 = sub(1 | 0)(3 | 0);
const test3_ = sub(1 | 0)(3 | 0);
export const test4 = 1 | 0;
const test4_ = 1 | 0;
export const test5 = ((y) => 1 | 0)("hello");
const test5_ = ((y) => 1 | 0)("hello");
export const test6 = ((x) => x)(1 | 0);
const test6_ = ((x) => x)(1 | 0);
export { test1_ as "test1'" };
export { test2_ as "test2'" };
export { test3_ as "test3'" };
export { $const as "const" };
export { test4_ as "test4'" };
export { test5_ as "test5'" };
export { test6_ as "test6'" };
export { test7_ as "test7'" };
