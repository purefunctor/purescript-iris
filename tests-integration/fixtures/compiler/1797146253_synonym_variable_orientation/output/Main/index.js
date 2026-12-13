export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function wrap(x) {
  return {
    tag: "Box",
    _1: x
  };
}
export function unbox($box) {
  if ($box.tag === "Box") {
    const { _1: x } = $box;
    return x;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function result(x) {
  return unbox(wrap(x));
}
export function unwrap($box) {
  if ($box.tag === "Box") {
    const { _1: x } = $box;
    return x;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function reverse(x) {
  return unwrap({
    tag: "Box",
    _1: x
  });
}
