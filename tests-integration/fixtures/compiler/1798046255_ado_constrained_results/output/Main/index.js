export const Box = ($value0) => ($value1) => ({
  tag: "Box",
  _1: $value0,
  _2: $value1
});
export function offset(dictionary) {
  return dictionary.offset;
}
export function map($function) {
  return ($box) => {
    if ($box.tag === "Box") {
      const { _2: value } = $box;
      return (offsetDict) => ({
        tag: "Box",
        _1: /* @__PURE__ */ offset(offsetDict),
        _2: $function(value)
      });
    } else {
      throw new Error("Pattern match failure");
    }
  };
}
export function apply($box) {
  if ($box.tag === "Box") {
    const { _1: count, _2: $function } = $box;
    return ($box$1) => {
      if ($box$1.tag === "Box") {
        const { _2: value } = $box$1;
        return (offsetDict) => ({
          tag: "Box",
          _1: count,
          _2: $function(value)
        });
      } else {
        throw new Error("Pattern match failure");
      }
    };
  } else {
    throw new Error("Pattern match failure");
  }
}
export const offset1 = { offset: 10 | 0 };
export const applied = /* @__PURE__ */ apply(/* @__PURE__ */ apply(/* @__PURE__ */ map((first) => (second) => (third) => [
  first,
  second,
  third
])({
  tag: "Box",
  _1: 0 | 0,
  _2: 1 | 0
})(offset1))({
  tag: "Box",
  _1: 0 | 0,
  _2: 2 | 0
})(offset1))({
  tag: "Box",
  _1: 0 | 0,
  _2: 3 | 0
})(offset1);
