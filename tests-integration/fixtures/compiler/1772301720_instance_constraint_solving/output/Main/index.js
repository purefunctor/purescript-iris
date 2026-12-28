export function eq(dictionary) {
  return dictionary.eq;
}
export function eqArray(eqADict) {
  return { eq: ($array) => ($array$1) => false };
}
export function test3(eqADict) {
  return (x) => (y) => /* @__PURE__ */ eq(eqADict)(x)(y);
}
export const eqInt = { eq: ($int) => ($int$1) => true };
export const test = true;
export const test2 = false;
