export const Added = "Added";
export const Reordered = "Reordered";
export const Omitted = "Omitted";
export function value(dictionary) {
  return dictionary.value;
}
export function other(dictionary) {
  return dictionary.other;
}
export function handle(dictionary) {
  return dictionary.handle;
}
export const valueInt = { value: 42 | 0 };
export const otherInt = { other: 1 | 0 };
export const handlerAdded = { handle: (valueIntDict) => (otherIntDict) => ($added) => /* @__PURE__ */ value(valueIntDict) };
export const valueBoolean = { value: true };
export const handlerReordered = { handle: (valueIntDict) => (otherIntDict) => ($reordered) => /* @__PURE__ */ value(valueIntDict) };
export const handlerOmitted = { handle: (valueIntDict) => (otherIntDict) => ($omitted) => 7 | 0 };
export const added = 42 | 0;
export const reordered = 42 | 0;
export const omitted = 7 | 0;
