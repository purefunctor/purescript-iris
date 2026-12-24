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
export function outer(count) {
  const alpha = ($int) => {
    return link(boxed);
  };
  const link = (box) => {
    if (alpha(0 | 0)) {
      return true;
    } else {
      return use(box);
    }
  };
  const use = (box$1) => {
    if (link(box$1)) {
      return unbox(box$1).run(true);
    } else {
      return unbox(box$1).run(false);
    }
  };
  return alpha(count);
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
