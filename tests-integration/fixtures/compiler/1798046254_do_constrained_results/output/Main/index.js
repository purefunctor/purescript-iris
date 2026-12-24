export const Box = ($value0) => ($value1) => ({
  tag: "Box",
  _1: $value0,
  _2: $value1
});
export function offset(dictionary) {
  return dictionary.offset;
}
export function bind($box) {
  if ($box.tag === "Box") {
    const { _2: value } = $box;
    return (next) => {
      return (offsetDict) => {
        const $scrutinee = next(value);
        if ($scrutinee.tag === "Box") {
          const { _2: result } = $scrutinee;
          return {
            tag: "Box",
            _1: /* @__PURE__ */ offset(offsetDict),
            _2: result
          };
        }
        throw new Error("Pattern match failure");
      };
    };
  } else {
    throw new Error("Pattern match failure");
  }
}
export const offset1 = { offset: 10 | 0 };
export const discard = bind;
export const bound = /* @__PURE__ */ bind({
  tag: "Box",
  _1: 0 | 0,
  _2: 1 | 0
})(($int) => /* @__PURE__ */ bind({
  tag: "Box",
  _1: 0 | 0,
  _2: 2 | 0
})((second) => ({
  tag: "Box",
  _1: 0 | 0,
  _2: second
}))(offset1))(offset1);
export const discarded = /* @__PURE__ */ discard({
  tag: "Box",
  _1: 0 | 0,
  _2: 1 | 0
})(($int) => /* @__PURE__ */ discard({
  tag: "Box",
  _1: 0 | 0,
  _2: 2 | 0
})(($int$1) => ({
  tag: "Box",
  _1: 0 | 0,
  _2: 3 | 0
}))(offset1))(offset1);
