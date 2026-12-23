export function missing(dictionary) {
  return dictionary.missing;
}
export function handle(dictionary) {
  return dictionary.handle;
}
export const handlerInt = { handle: (missingIntDict) => ($int) => /* @__PURE__ */ missing(missingIntDict) };
