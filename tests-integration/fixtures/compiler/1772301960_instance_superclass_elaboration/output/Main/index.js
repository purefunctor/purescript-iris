export function eq(dictionary) {
  return dictionary.eq;
}
export function compare(dictionary) {
  return dictionary.compare;
}
export function test(ordADict) {
  return (x) => ordADict.Eq0().eq(x)(x) ? ordADict.compare(x)(x) : ordADict.compare(x)(x);
}
