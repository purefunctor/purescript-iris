export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function unbox($box) {
  if ($box.tag === "Box") {
    const { _1: x } = $box;
    return x;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function box(x) {
  return {
    tag: "Box",
    _1: x
  };
}
export function consume($box) {
  if ($box.tag === "Box") {
    const { _1: x } = $box;
    return x;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function argument(x) {
  return consume(box(x));
}
export const boxed = {
  tag: "Box",
  _1: 0 | 0
};
export const result = unbox(boxed);
