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
export function use(box) {
  if (link(box)) {
    return unbox(box).run(true);
  } else {
    return unbox(box).run(false);
  }
}
export function link(box) {
  if (alpha(0 | 0)) {
    return true;
  } else {
    return use(box);
  }
}
export function alpha($int) {
  return link(boxed);
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
