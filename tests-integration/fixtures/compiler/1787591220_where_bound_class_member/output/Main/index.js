export function name(dictionary) {
  return dictionary.name;
}
export function use(namedADict) {
  return (value) => namedADict.name(value);
}
export function useLet(namedADict) {
  return (value) => namedADict.name(value);
}
export const namedString = { name: (value) => value };
