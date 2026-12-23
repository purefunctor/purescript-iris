export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function warned(warnMessageDict) {
  return 0 | 0;
}
export function twiceWithGiven(warnGivenDict) {
  return {
    tag: "Pair",
    _1: /* @__PURE__ */ warned({}),
    _2: /* @__PURE__ */ warned({})
  };
}
export const twice = {
  tag: "Pair",
  _1: /* @__PURE__ */ warned({}),
  _2: /* @__PURE__ */ warned({})
};
