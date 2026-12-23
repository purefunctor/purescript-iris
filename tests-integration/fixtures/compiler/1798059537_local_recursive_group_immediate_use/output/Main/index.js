import * as Data_Function from "../Data.Function/index.js";
import * as $runtime from "../runtime.js";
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
  let $lazy_zeta;
  let $lazy_alpha;
  $lazy_zeta = $runtime.binding("zeta", () => {
    return unbox($lazy_alpha()(1 | 0)).run(count);
  });
  $lazy_alpha = $runtime.binding("alpha", () => {
    return (number) => number === (0 | 0) ? boxed : Data_Function.const(boxed)(($argument0) => $lazy_zeta());
  });
  const zeta = $lazy_zeta();
  const alpha = $lazy_alpha();
  return zeta;
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
