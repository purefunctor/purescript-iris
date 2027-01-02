export function method(dictionary) {
  return dictionary.method;
}
export function test(myClassADict) {
  return (x) => {
    const bar = (y) => {
      return method(myClassADict)(y);
    };
    const baz = (myClassIntDict) => {
      return method(myClassIntDict)(42 | 0);
    };
    return bar(x);
  };
}
export const myClassInt = { method: ($int) => 42 | 0 };
