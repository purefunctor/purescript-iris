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
const tellProxyDict = /* @__PURE__ */ tellProxy({});
const tellProxyDictTell = /* @__PURE__ */ tell(tellProxyDict);
export const undetermined = ((proxy) => ({
  tag: "Pair",
  _1: /* @__PURE__ */ tellProxyDictTell(proxy),
  _2: /* @__PURE__ */ tellProxyDictTell(proxy)
}))("Proxy");
