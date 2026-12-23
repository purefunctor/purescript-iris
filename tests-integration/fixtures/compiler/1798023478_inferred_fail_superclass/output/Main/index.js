export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function forbidden(failBesideTextQuoteADict) {
  return ($a) => 0 | 0;
}
export function never(dictionary) {
  return dictionary.never;
}
export function wrapper(neverADict) {
  return (x) => ({
    tag: "Pair",
    _1: /* @__PURE__ */ never(neverADict)(x),
    _2: /* @__PURE__ */ forbidden(/* @__PURE__ */ neverADict.Fail0())(x)
  });
}
