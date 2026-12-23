import * as $runtime from "../runtime.js";
export const Leaf = "Leaf";
export const Node = ($value0) => ($value1) => ({
  tag: "Node",
  _1: $value0,
  _2: $value1
});
export function render(dictionary) {
  return dictionary.render;
}
export function other(dictionary) {
  return dictionary.other;
}
export function trace(f) {
  return f;
}
const $lazy_renderTree = $runtime.binding("renderTree", () => {
  return { render: debug ? trace(/* @__PURE__ */ render($lazy_renderTree())) : ($tree) => 1 | 0 };
});
export const otherInt = { other: ($int) => 1 | 0 };
export const debug = false;
export const renderTree = $lazy_renderTree();
export const result = /* @__PURE__ */ render($lazy_renderTree())("Leaf");
