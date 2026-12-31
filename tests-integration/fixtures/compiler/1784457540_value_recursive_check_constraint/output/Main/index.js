export function append(dictionary) {
  return dictionary.append;
}
export function test(semigroupADict) {
  return (value) => {
    const append$1 = semigroupADict.append;
    return /* @__PURE__ */ append$1(value)(/* @__PURE__ */ test(semigroupADict)(value));
  };
}
