export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function describe(dictionary) {
  return dictionary.describe;
}
export function render(describeBoxIntDict) {
  return (count) => count === (0 | 0) ? /* @__PURE__ */ describe(describeBoxIntDict)({
    tag: "Box",
    _1: next(count)
  }) : "done";
}
export function next(count) {
  if (count === (0 | 0) || /* @__PURE__ */ render(describeBox)(count) === "done") {
    return count;
  } else {
    return count + (1 | 0) | 0;
  }
}
export const describeBox = { describe: ($box) => "instance" };
