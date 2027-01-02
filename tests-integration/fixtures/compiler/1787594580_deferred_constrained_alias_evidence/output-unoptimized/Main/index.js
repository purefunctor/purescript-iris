export function name(dictionary) {
  return dictionary.name;
}
export function select(namedSelectedDict) {
  return name(namedSelectedDict);
}
export const namedTypeString = { name: "x" };
export const test = /* @__PURE__ */ (() => {
  const alias = select;
  return /* @__PURE__ */ alias(namedTypeString);
})();
