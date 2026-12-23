export const Proxy = "Proxy";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function warned(warnBesideTextQuoteADict) {
  return ($proxy) => 0 | 0;
}
export function count(dictionary) {
  return dictionary.count;
}
export const inferred = /* @__PURE__ */ warned({})("Proxy");
export const declared = /* @__PURE__ */ warned({})("Proxy");
export const twice = ((proxy) => ({
  tag: "Pair",
  _1: /* @__PURE__ */ warned({})(proxy),
  _2: /* @__PURE__ */ warned({})(proxy)
}))("Proxy");
export const countInt = { count: ($int) => /* @__PURE__ */ warned({})("Proxy") };
