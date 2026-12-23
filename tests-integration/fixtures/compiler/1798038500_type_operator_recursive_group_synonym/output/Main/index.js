export const Proxy = "Proxy";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Apply = ($value0) => ($value1) => ({
  tag: "Apply",
  _1: $value0,
  _2: $value1
});
export const Uses = ($value0) => ($value1) => ({
  tag: "Uses",
  _1: $value0,
  _2: $value1
});
export function alias($uses) {
  if ($uses.tag === "Uses") {
    const { _2: a } = $uses;
    return a;
  } else {
    throw new Error("Pattern match failure");
  }
}
