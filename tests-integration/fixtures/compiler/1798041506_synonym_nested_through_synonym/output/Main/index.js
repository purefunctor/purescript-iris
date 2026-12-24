export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function through($int) {
  return (x) => {
    return {
      tag: "Box",
      _1: x
    };
  };
}
export function mixed($int) {
  return (x) => {
    return {
      tag: "Box",
      _1: x
    };
  };
}
export function applied(f) {
  return f(0 | 0)("text");
}
