export function parent(dictionary) {
  return dictionary.parent;
}
export function child(dictionary) {
  return dictionary.child;
}
export function useParent(childDict) {
  return /* @__PURE__ */ parent(/* @__PURE__ */ childDict.Parent0())(1 | 0);
}
export const parent1 = {};
export const child1 = {};
export const main = /* @__PURE__ */ useParent(child1);
