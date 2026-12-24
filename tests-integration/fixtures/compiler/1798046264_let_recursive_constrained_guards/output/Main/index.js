import * as $runtime from "../runtime.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function offset(dictionary) {
  return dictionary.offset;
}
export function constant(offsetDict) {
  return ($int) => /* @__PURE__ */ offset(offsetDict);
}
export function never($box) {
  return ($function) => {
    return false;
  };
}
export function choose(condition) {
  return ($function) => {
    let $lazy_chosen;
    $lazy_chosen = $runtime.binding("chosen", () => {
      if (condition) {
        return $function;
      }
      if (never({
        tag: "Box",
        _1: $function
      })((value) => $lazy_chosen()(value))) {
        return (offsetDict) => /* @__PURE__ */ $function(offsetDict);
      }
      if (true) {
        return (offsetDict$1) => /* @__PURE__ */ $function(offsetDict$1);
      }
      throw new Error("Pattern match failure");
    });
    const chosen = $lazy_chosen();
    return chosen(1 | 0);
  };
}
export const offset1 = { offset: 10 | 0 };
export const results = [choose(true)((offsetDict) => /* @__PURE__ */ constant(offsetDict)), choose(false)((offsetDict$1) => /* @__PURE__ */ constant(offsetDict$1))];
