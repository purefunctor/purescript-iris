export function eq(dictionary) {
  return dictionary.eq;
}
export function compare(dictionary) {
  return dictionary.compare;
}
export function test1(eqADict) {
  return (x) => /* @__PURE__ */ eq(eqADict)(x)(x) ? /* @__PURE__ */ eq(eqADict)(x)(x) : false;
}
export function test2(ordADict) {
  return (eqADict) => {
    return (x) => /* @__PURE__ */ eq(eqADict)(x)(x) ? /* @__PURE__ */ compare(ordADict)(x)(x) : /* @__PURE__ */ compare(ordADict)(x)(x);
  };
}
