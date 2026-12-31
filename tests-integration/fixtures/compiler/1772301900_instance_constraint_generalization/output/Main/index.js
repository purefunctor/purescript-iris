export function eq(dictionary) {
  return dictionary.eq;
}
export function compare(dictionary) {
  return dictionary.compare;
}
export function test1(eqADict) {
  return (x) => eq(eqADict)(x)(x) ? eq(eqADict)(x)(x) : false;
}
export function test2(ordADict) {
  return (eqADict) => {
    return (x) => eq(eqADict)(x)(x) ? compare(ordADict)(x)(x) : compare(ordADict)(x)(x);
  };
}
