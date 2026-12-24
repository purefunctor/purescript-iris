export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function show(dictionary) {
  return dictionary.show;
}
export function value(showBDict) {
  return ($int) => (showBDict$1) => (x) => ({
    tag: "Box",
    _1: x
  });
}
export function shown(crash) {
  return (showBDict) => ($int) => (showBDict$1) => (x) => ({
    tag: "Box",
    _1: crash(/* @__PURE__ */ show(showBDict$1)(x))
  });
}
