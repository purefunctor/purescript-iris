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
export const coercibleTypeBoxIntBoxString = {};
export const wrong = unbox({
  tag: "Box",
  _1: 1 | 0
});
