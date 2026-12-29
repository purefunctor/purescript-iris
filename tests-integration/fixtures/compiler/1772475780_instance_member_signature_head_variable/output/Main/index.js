import * as $runtime from "../runtime.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function show(dictionary) {
  return dictionary.show;
}
export function showBox(showADict) {
  return { show: ($box) => {
    if ($box.tag === "Box") {
      return /* @__PURE__ */ show(showADict)($box._1);
    } else {
      throw $runtime.patternFailure();
    }
  } };
}
