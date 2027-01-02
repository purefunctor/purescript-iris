export function method(dictionary) {
  return dictionary.method;
}
export function test(myClassADict) {
  return (x) => myClassADict.method(x);
}
export const myClassInt = { method: ($int) => 42 | 0 };
