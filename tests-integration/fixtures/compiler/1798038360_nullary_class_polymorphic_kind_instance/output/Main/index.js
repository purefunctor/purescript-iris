export function parent(dictionary) {
  return dictionary.parent;
}
export function child(dictionary) {
  return dictionary.child;
}
export function useParent(childDict) {
  return /* @__PURE__ */ parent(/* @__PURE__ */ childDict.Parent0())(1 | 0);
}
export const parent1 = { parent: (a) => a };
export const child1 = {
  Parent0: () => parent1,
  child: (a) => /* @__PURE__ */ parent(parent1)(a)
};
export const main = /* @__PURE__ */ useParent(child1);
