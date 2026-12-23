export const Proxy = "Proxy";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function tell(dictionary) {
  return dictionary.tell;
}
export function tellProxy(warnBesideTextQuoteADict) {
  return { tell: ($proxy) => 1 | 0 };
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
const tellProxyStringDict = /* @__PURE__ */ tellProxy({});
const tellProxyStringDictTell = /* @__PURE__ */ tell(tellProxyStringDict);
export const funTypeIntString = { fun: ($int) => "Proxy" };
export const known = ((proxy) => ({
  tag: "Pair",
  _1: /* @__PURE__ */ tellProxyStringDictTell(proxy),
  _2: /* @__PURE__ */ tellProxyStringDictTell(proxy)
}))(/* @__PURE__ */ later(/* @__PURE__ */ later1(/* @__PURE__ */ give1(funTypeIntString)))(1 | 0));
