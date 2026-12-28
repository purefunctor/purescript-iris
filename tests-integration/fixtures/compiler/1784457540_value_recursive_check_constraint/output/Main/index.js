export function append(dictionary) {
  return dictionary.append;
}
export function test(semigroupADict) {
  return (value) => /* @__PURE__ */ (0, semigroupADict.append)(value)(/* @__PURE__ */ test(semigroupADict)(value));
}
