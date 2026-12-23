export const Proxy = "Proxy";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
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
export function tell(dictionary) {
  return dictionary.tell;
}
export function outer(dictionary) {
  return dictionary.outer;
}
export function outerProxy(tellADict) {
  return { outer: /* @__PURE__ */ tell(tellADict) };
}
export function need(dictionary) {
  return dictionary.need;
}
export function tellTypeProxy(needABDict) {
  return { tell: ($proxy) => 1 | 0 };
}
export function same(proxy) {
  return proxy;
}
export function waiting(needABDict) {
  return (x) => {
    return ((proxy) => {
      const outerProxyDict = /* @__PURE__ */ outerProxy(/* @__PURE__ */ tellTypeProxy(needABDict));
      return {
        tag: "Pair",
        _1: /* @__PURE__ */ outer(outerProxyDict)(proxy),
        _2: /* @__PURE__ */ outer(outerProxyDict)(proxy)
      };
    })(/* @__PURE__ */ later(/* @__PURE__ */ later1(/* @__PURE__ */ give1(funTypeProxyProxy)))(same(x)));
  };
}
export const funTypeProxyProxy = { fun: ($proxy) => "Proxy" };
