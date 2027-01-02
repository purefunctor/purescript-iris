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
export const handlerReordered = { handle: (parentIntDict) => (childBDict) => ($reordered) => ($c) => childBDict.child };
export const handlerSuperclass = { handle: (parentIntDict) => (childBDict) => ($superclass) => ($c) => childBDict.Parent0().parent };
export const reordered = 6 | 0;
export const superclass = 5 | 0;
