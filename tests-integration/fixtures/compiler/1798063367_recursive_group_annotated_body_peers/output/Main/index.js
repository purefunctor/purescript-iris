export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function unbox($box) {
  if ($box.tag === "Box") {
    const { _1: value } = $box;
    return value;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function zeta($int) {
  return unbox(alpha(1 | 0)).run(1 | 0);
}
export function alpha($int) {
  const use = zeta;
  return boxed;
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
