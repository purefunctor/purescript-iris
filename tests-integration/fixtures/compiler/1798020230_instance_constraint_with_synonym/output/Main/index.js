export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function describe(dictionary) {
  return dictionary.describe;
}
export function outer(dictionary) {
  return dictionary.outer;
}
export function outerBox(describeIdADict) {
  return { outer: ($box) => {
    if ($box.tag === "Box") {
      const { _1: a } = $box;
      return /* @__PURE__ */ describe(describeIdADict)(a);
    } else {
      throw new Error("Pattern match failure");
    }
  } };
}
export const describeInt = { describe: ($int) => "Int" };
export const test = /* @__PURE__ */ outer(/* @__PURE__ */ outerBox(describeInt))({
  tag: "Box",
  _1: 1 | 0
});
