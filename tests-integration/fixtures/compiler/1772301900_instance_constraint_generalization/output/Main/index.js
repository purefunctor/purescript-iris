export function eq(dictionary) {
  return dictionary.eq;
}
export function compare(dictionary) {
  return dictionary.compare;
}
export function test1(eqADict) {
  return (x) => eqADict.eq(x)(x) ? eqADict.eq(x)(x) : false;
}
export function test2(ordADict) {
  return (eqADict) => {
    return (x) => eqADict.eq(x)(x) ? ordADict.compare(x)(x) : ordADict.compare(x)(x);
  };
}
