import * as $runtime from "../runtime.js";
export const Local = ($value0) => ({
  tag: "Local",
  _1: $value0
});
export const Repeated = "Repeated";
function $default(dictionary) {
  return dictionary.default;
}
export function size($local) {
  if ($local.tag === "Local") {
    const { _1: n } = $local;
    return n;
  } else {
    throw new Error("Pattern match failure");
  }
}
export function second($a) {
  return (b) => {
    return b;
  };
}
const $lazy_defaultLocal = $runtime.binding("defaultLocal", () => {
  const inner = size(/* @__PURE__ */ $default($lazy_defaultLocal()));
  const $result = {
    tag: "Local",
    _1: inner
  };
  return { default: $result };
});
const $lazy_defaultRepeated = $runtime.binding("defaultRepeated", () => {
  return { default: second(($argument0) => /* @__PURE__ */ $default($lazy_defaultRepeated()))(/* @__PURE__ */ $default($lazy_defaultRepeated())) };
});
export const defaultLocal = $lazy_defaultLocal();
export const defaultRepeated = $lazy_defaultRepeated();
export { $default as "default" };
