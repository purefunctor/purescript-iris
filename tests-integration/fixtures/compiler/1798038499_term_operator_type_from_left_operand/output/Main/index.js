export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function unbox($box) {
  if ($box.tag === "Box") {
    const { _1: a } = $box;
    return a;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function describe(dictionary) {
  return dictionary.describe;
}
export function polymorphic(box) {
  return unbox(box)("argument");
}
export function constrained(box) {
  return /* @__PURE__ */ unbox(box)(describeInt)(1 | 0);
}
export function chained(box) {
  return unbox(unbox(box)("first"))(true);
}
export function section(box) {
  return (section145) => unbox(box)(section145);
}
export const describeInt = { describe: ($int) => "int" };
