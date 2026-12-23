export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function polymorphic(a) {
  return ($b) => {
    return {
      tag: "Box",
      _1: a
    };
  };
}
export function constrained(a) {
  return (markerIntDict) => ($int) => ({
    tag: "Box",
    _1: a
  });
}
export function polymorphicResult($box) {
  if ($box.tag === "polymorphic") {
    return 1 | 0;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function constrainedResult($box) {
  if ($box.tag === "constrained") {
    return 1 | 0;
  } else {
    throw new Error("Pattern match failure");
  }
}
export const markerTypeInt = {};
