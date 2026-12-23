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
export function keep(value) {
  return ($b) => {
    return value;
  };
}
export function alpha(count) {
  if (count === (0 | 0)) {
    return boxed;
  } else {
    return Data_Function.const(boxed)(($argument0) => zeta(count));
  }
}
export const identities = { run: (value) => value };
export const boxed = {
  tag: "Box",
  _1: identities
};
export const offset = 1 | 0;
export const zeta = /* @__PURE__ */ (() => {
  const $function = Data_Function.const((n) => unbox(alpha(n)).run(n));
  let $result;
  $case: {
    const alpha$1 = offset;
    $result = alpha$1;
    break $case;
  }
  return $function($result);
})();
