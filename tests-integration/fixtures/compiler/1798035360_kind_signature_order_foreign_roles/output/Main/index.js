export const A = ($value0) => ($value1) => ({
  tag: "A",
  _1: $value0,
  _2: $value1
});
export const B = ($value0) => ($value1) => ({
  tag: "B",
  _1: $value0,
  _2: $value1
});
export function check(coercibleABDict) {
  return ($a) => ($b) => 0 | 0;
}
export function test(x) {
  return (y) => {
    return /* @__PURE__ */ check({})(x)(y);
  };
}
