export const Proxy = "Proxy";
export const Box = "Box";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function tell(dictionary) {
  return dictionary.tell;
}
export function tellTypeBox(warnTextDict) {
  return { tell: ($proxy) => 1 | 0 };
}
export function outer(dictionary) {
  return dictionary.outer;
}
export function outerProxy(tellADict) {
  return { outer: /* @__PURE__ */ tell(tellADict) };
}
export function fun(dictionary) {
  return dictionary.fun;
}
export function give(dictionary) {
  return dictionary.give;
}
export function give1(funABDict) {
  return { give: /* @__PURE__ */ fun(funABDict) };
}
export function later(dictionary) {
  return dictionary.later;
}
export function later1(giveABDict) {
  return { later: /* @__PURE__ */ give(giveABDict) };
}
const tellTypeBoxEvidenceDict = /* @__PURE__ */ tellTypeBox({});
const outerProxyBoxDict = /* @__PURE__ */ outerProxy(tellTypeBoxEvidenceDict);
const outerProxyBoxDictOuter = /* @__PURE__ */ outer(outerProxyBoxDict);
export const funTypeIntBox = { fun: ($int) => "Proxy" };
export const run1 = ((proxy) => ({
  tag: "Pair",
  _1: /* @__PURE__ */ outerProxyBoxDictOuter(proxy),
  _2: /* @__PURE__ */ outerProxyBoxDictOuter(proxy)
}))(/* @__PURE__ */ later(/* @__PURE__ */ later1(/* @__PURE__ */ give1(funTypeIntBox)))(1 | 0));
