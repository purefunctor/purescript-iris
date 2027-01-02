export function map(dictionary) {
  return dictionary.map;
}
export function functorWrapType(functorWDict) {
  return { map: (f) => (x) => map(functorWDict)(f)(x) };
}
