export function eq(dictionary) {
  return dictionary.eq;
}
export function test(eqADict) {
  return (a) => eq(eqADict)(a)(a);
}
