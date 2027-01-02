export function name(dictionary) {
  return dictionary.name;
}
export function select(namedSelectedDict) {
  return name(namedSelectedDict);
}
export const namedTypeString = { name: "x" };
export const test = (() => {
  const alias = select;
  return alias(namedTypeString);
})();
