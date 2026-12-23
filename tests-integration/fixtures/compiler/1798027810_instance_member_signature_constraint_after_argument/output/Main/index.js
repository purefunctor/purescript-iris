export function value(dictionary) {
  return dictionary.value;
}
export function other(dictionary) {
  return dictionary.other;
}
export function handle(dictionary) {
  return dictionary.handle;
}
export const handlerInt = { handle: (otherIntDict) => (valueIntDict) => ($int) => (otherIntDict$1) => (flag) => flag ? /* @__PURE__ */ value(valueIntDict) : /* @__PURE__ */ other(otherIntDict$1) };
const handlerIntDictHandle = /* @__PURE__ */ handle(handlerInt);
export const valueInt = { value: 42 | 0 };
export const otherInt = { other: 1 | 0 };
export const handled = [/* @__PURE__ */ handlerIntDictHandle(valueInt)(7 | 0)(otherInt)(true), /* @__PURE__ */ handlerIntDictHandle(valueInt)(7 | 0)(otherInt)(false)];
