export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function offset(dictionary) {
  return dictionary.offset;
}
export function map($function) {
  return ($box) => {
    if ($box.tag === "Box") {
      const { _1: value } = $box;
      return {
        tag: "Box",
        _1: /* @__PURE__ */ $function(offset1)(value)
      };
    } else {
      throw new Error("Pattern match failure");
    }
  };
}
export function pair(left) {
  return (right) => {
    return [left, right];
  };
}
export const offset1 = { offset: 10 | 0 };
export const applied = map((offsetDict) => (value) => pair(value)(/* @__PURE__ */ offset(offsetDict)))({
  tag: "Box",
  _1: 1 | 0
});
