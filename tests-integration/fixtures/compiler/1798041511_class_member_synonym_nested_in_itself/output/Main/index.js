export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function make(dictionary) {
  return dictionary.make;
}
export const makeInt = { make: ($int) => (x) => ({
  tag: "Box",
  _1: x
}) };
export const applied = /* @__PURE__ */ make(makeInt)(0 | 0)("text");
