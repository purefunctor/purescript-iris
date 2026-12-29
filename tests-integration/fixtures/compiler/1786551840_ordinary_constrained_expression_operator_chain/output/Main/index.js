export function append(dictionary) {
  return dictionary.append;
}
export const semigroupString = { append: (left) => (right) => left };
const semigroupStringDictAppend = /* @__PURE__ */ append(semigroupString);
export const ordinaryConstrainedOperatorChain = "first";
