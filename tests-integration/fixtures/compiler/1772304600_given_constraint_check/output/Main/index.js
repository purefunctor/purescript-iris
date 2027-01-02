export function eq(dictionary) {
  return dictionary.eq;
}
export function test(eqADict) {
  return (a) => eqADict.eq(a)(a);
}
