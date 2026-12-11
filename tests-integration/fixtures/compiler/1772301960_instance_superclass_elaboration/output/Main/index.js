export function eq(dictionary) {
  return dictionary.eq;
}
export function compare(dictionary) {
  return dictionary.compare;
}
export function test(ordADict) {
  return (x) => /* @__PURE__ */ eq(/* @__PURE__ */ ordADict.Eq0())(x)(x) ? /* @__PURE__ */ compare(ordADict)(x)(x) : /* @__PURE__ */ compare(ordADict)(x)(x);
}
