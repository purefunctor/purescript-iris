import * as Data_Function from "../Data.Function/index.js";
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
export function alpha(count) {
  if (count === (0 | 0)) {
    return boxed;
  } else {
    return Data_Function.const(boxed)(($argument0) => zeta);
  }
}
export function alphaCount(count) {
  if (count === (0 | 0)) {
    return zeta;
  } else {
    return count;
  }
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
export const zeta = unbox(alpha(1 | 0)).run(alphaCount(1 | 0));
