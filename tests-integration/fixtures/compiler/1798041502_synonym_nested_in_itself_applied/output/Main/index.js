export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function two(f) {
  return f(0 | 0)("text");
}
export function three(f) {
  return f(0 | 0)("text")("c");
}
export function partial(f) {
  return f(0 | 0)(1 | 0);
}
export function expanded(f) {
  return f;
}
export function polymorphic(f) {
  return (x) => {
    return (y) => {
      return f(x)(y);
    };
  };
}
export function specialised(f) {
  return polymorphic(f)(0 | 0)("text");
}
