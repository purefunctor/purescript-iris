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
export function keep(text) {
  const narrow = ($argument0) => {
    return unbox(make(text)(boxed)).run(text);
  };
  const wide = ($argument0$1) => {
    return make(text)(make(text)(boxed));
  };
  return boxed;
}
export function make(text) {
  return (box) => {
    const ignored = ($argument0) => {
      return keep(text);
    };
    return box;
  };
}
export function siblings(pass) {
  const narrow = unbox(pass(boxed)).run(1 | 0);
  const wide = pass(pass(boxed));
  return wide;
}
export function dependent(pass) {
  const narrow = unbox(pass(boxed)).run(1 | 0);
  const base = pass(pass(boxed));
  return base;
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
