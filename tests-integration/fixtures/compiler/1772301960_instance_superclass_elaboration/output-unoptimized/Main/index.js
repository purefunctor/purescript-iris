export function eq(dictionary) {
  return dictionary.eq;
}
export function compare(dictionary) {
  return dictionary.compare;
}
export function test(ordADict) {
  return (x) => eq(ordADict.Eq0())(x)(x) ? compare(ordADict)(x)(x) : compare(ordADict)(x)(x);
}
