import * as $runtime from "../runtime.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function map(dictionary) {
  return dictionary.map;
}
export const functorBox = /* @__PURE__ */ (() => {
  return { map: (f) => {
    return ($box) => {
      if ($box.tag === "Box") {
        return {
          tag: "Box",
          _1: f($box._1)
        };
      } else {
        throw $runtime.patternFailure();
      }
    };
  } };
})();
