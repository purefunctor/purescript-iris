import * as $runtime from "../runtime.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function apply($box) {
  if ($box.tag === "Box") {
    const { _1: f } = $box;
    return f(0 | 0)(0 | 0);
  } else {
    throw $runtime.patternFailure();
  }
}
export const boxed = {
  tag: "Box",
  _1: ($a) => ($b) => []
};
export const result = apply(boxed);
