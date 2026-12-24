export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function identity($function) {
  return (x) => {
    return {
      tag: "Box",
      _1: x
    };
  };
}
export function boxes($t) {
  return (x) => {
    return {
      tag: "Box",
      _1: x
    };
  };
}
export function applied(f) {
  return f((x) => x)("text");
}
