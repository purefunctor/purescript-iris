export function map(dictionary) {
  return dictionary.map;
}
export function functorWrapType(functorWDict) {
  return { map: (f) => (x) => functorWDict.map(f)(x) };
}
