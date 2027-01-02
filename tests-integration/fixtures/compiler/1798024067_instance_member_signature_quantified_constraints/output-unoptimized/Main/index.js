export const Reordered = "Reordered";
export const Superclass = "Superclass";
export function parent(dictionary) {
  return dictionary.parent;
}
export function child(dictionary) {
  return dictionary.child;
}
export function handle(dictionary) {
  return dictionary.handle;
}
export const parentInt = { parent: 5 | 0 };
export const childInt = {
  Parent0: () => parentInt,
  child: 6 | 0
};
export const handlerReordered = { handle: (parentIntDict) => (childBDict) => ($reordered) => ($c) => child(childBDict) };
export const handlerSuperclass = { handle: (parentIntDict) => (childBDict) => ($superclass) => ($c) => parent(childBDict.Parent0()) };
export const reordered = /* @__PURE__ */ handle(handlerReordered)(parentInt)(childInt)("Reordered")(0 | 0);
export const superclass = handle(handlerSuperclass)(parentInt)(childInt)("Superclass")(0 | 0);
