export function compose(dictionary) {
  return dictionary.compose;
}
export function make(n) {
  return n;
}
export function test(x) {
  return x;
}
export const semigroupoidFn = { compose: (f) => (g) => (x) => f(g(x)) };
