export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Apply = ($value0) => ($value1) => ({
  tag: "Apply",
  _1: $value0,
  _2: $value1
});
export function apply($apply) {
  if ($apply.tag === "Apply") {
    const { _1: a } = $apply;
    return a;
  } else {
    throw new Error("Pattern match failure");
  }
}
