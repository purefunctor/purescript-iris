export function value(dictionary) {
  return dictionary.value;
}
export function other(dictionary) {
  return dictionary.other;
}
export function handle(dictionary) {
  return dictionary.handle;
}
export const handlerInt = { handle: (valueIntDict) => ($int) => (otherIntDict) => (flag) => flag ? value(valueIntDict) : other(otherIntDict) };
const handlerIntDictHandle = /* @__PURE__ */ handle(handlerInt);
export const valueInt = { value: 42 | 0 };
export const otherInt = { other: 1 | 0 };
export const handled = [handlerIntDictHandle(valueInt)(7 | 0)(otherInt)(true), handlerIntDictHandle(valueInt)(7 | 0)(otherInt)(false)];
