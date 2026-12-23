export const A = ($value0) => ({
  tag: "A",
  _1: $value0
});
export const Stop = "Stop";
export const B = ($value0) => ({
  tag: "B",
  _1: $value0
});
export function unwrap(value) {
  if (value.tag === "A" && value._1.tag === "B") {
    const { _1: inner } = value._1;
    return inner;
  }
  if (value === "Stop") {
    return "Stop";
  }
  throw new Error("Pattern match failure");
}
export function wrap(value) {
  return {
    tag: "A",
    _1: {
      tag: "B",
      _1: value
    }
  };
}
