export const Dict = "Dict";
export function name(dictionary) {
  return dictionary.name;
}
export function nameDict(dictionary) {
  return { name: ($dict) => 1 | 0 };
}
export function nameArrayDict(dictionary) {
  return { name: ($array) => 2 | 0 };
}
export function unsolved(dict) {
  return /* @__PURE__ */ name(nameDict)(dict);
}
export function otherGiven(dictionary) {
  return (dicts) => ($dict) => /* @__PURE__ */ name(nameArrayDict)(dicts);
}
