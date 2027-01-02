export function name(dictionary) {
  return dictionary.name;
}
export function use(namedADict) {
  return (value) => {
    const alias = name;
    return alias(namedADict)(value);
  };
}
export function useLet(namedADict) {
  return (value) => {
    const alias = name;
    return alias(namedADict)(value);
  };
}
export const namedString = { name: (value) => value };
