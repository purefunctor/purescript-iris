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
export function keep(value) {
  return ($b) => {
    return value;
  };
}
export function zeta(n) {
  return unbox(alpha(n)).run(n);
}
export function alpha(n) {
  return keep(boxed)(($argument0) => zeta);
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
export const outer = /* @__PURE__ */ (() => {
  const alpha$1 = (n) => {
    return keep(boxed)(($argument0) => zeta$1);
  };
  const zeta$1 = (n$1) => {
    return unbox(alpha$1(n$1)).run(n$1);
  };
  return 1 | 0;
})();
