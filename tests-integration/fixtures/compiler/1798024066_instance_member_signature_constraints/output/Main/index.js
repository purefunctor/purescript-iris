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
export const handlerAdded = { handle: (valueBooleanDict) => (valueIntDict) => (otherIntDict) => ($added) => /* @__PURE__ */ value(valueBooleanDict) ? /* @__PURE__ */ value(valueIntDict) : /* @__PURE__ */ other(otherIntDict) };
export const valueBoolean = { value: true };
export const handlerReordered = { handle: (otherIntDict) => (valueIntDict) => ($reordered) => /* @__PURE__ */ value(valueIntDict) };
export const handlerOmitted = { handle: ($omitted) => 7 | 0 };
export const added = /* @__PURE__ */ handle(handlerAdded)(valueInt)(otherInt)("Added");
export const reordered = /* @__PURE__ */ handle(handlerReordered)(valueInt)(otherInt)("Reordered");
export const omitted = /* @__PURE__ */ handle(handlerOmitted)(valueInt)(otherInt)("Omitted");
