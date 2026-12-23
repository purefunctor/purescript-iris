export const Proxy = "Proxy";
export function tell(dictionary) {
  return dictionary.tell;
}
export function tellProxy(warnBesideTextQuoteADict) {
  return { tell: (a) => ($proxy) => a };
}
export function operators($a) {
  return ((proxy) => (($proxy) => 0 | 0)(/* @__PURE__ */ tellProxyDictTell(/* @__PURE__ */ tellProxyDictTell(proxy)(proxy))(proxy)))("Proxy");
}
const tellProxyDict = /* @__PURE__ */ tellProxy({});
const tellProxyDictTell = /* @__PURE__ */ tell(tellProxyDict);
