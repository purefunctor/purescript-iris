export function method(dictionary) {
  return dictionary.method;
}
export function test(myClassADict) {
  return (x) => /* @__PURE__ */ method(myClassADict)(x);
}
export const myClassInt = { method: ($int) => 42 | 0 };
