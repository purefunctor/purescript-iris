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
export function keep(value) {
  return ($b) => {
    return value;
  };
}
export function outer(count) {
  let $lazy_start;
  let $lazy_alpha;
  $lazy_start = $runtime.binding("start", () => {
    return ($int) => unbox($lazy_alpha()).run(true);
  });
  $lazy_alpha = $runtime.binding("alpha", () => {
    return keep(boxed)(($argument0) => $lazy_start()(0 | 0));
  });
  const start = $lazy_start();
  const alpha = $lazy_alpha();
  return start(count);
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
