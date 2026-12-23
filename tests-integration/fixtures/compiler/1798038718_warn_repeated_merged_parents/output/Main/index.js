export const Proxy = "Proxy";
export const Box = "Box";
export const Four = ($value0) => ($value1) => ($value2) => ($value3) => ({
  tag: "Four",
  _1: $value0,
  _2: $value1,
  _3: $value2,
  _4: $value3
});
export function tell(dictionary) {
  return dictionary.tell;
}
export function tellBox(warnTextDict) {
  return { tell: ($proxy) => 1 | 0 };
}
export function mid(dictionary) {
  return dictionary.mid;
}
export function midBox(tellBDict) {
  return { mid: ($proxy) => /* @__PURE__ */ tell(tellBDict) };
}
export function outerMid(dictionary) {
  return dictionary.outerMid;
}
export function outerMidProxyProxy(midABDict) {
  return { outerMid: /* @__PURE__ */ mid(midABDict) };
}
export function other(dictionary) {
  return dictionary.other;
}
export function otherBox(tellBDict) {
  return { other: ($proxy) => /* @__PURE__ */ tell(tellBDict) };
}
export function outerOther(dictionary) {
  return dictionary.outerOther;
}
export function outerOtherProxyProxy(otherABDict) {
  return { outerOther: /* @__PURE__ */ other(otherABDict) };
}
export function fun(dictionary) {
  return dictionary.fun;
}
export function delay(dictionary) {
  return dictionary.delay;
}
export function delayZ(funABDict) {
  return { delay: ($proxy) => /* @__PURE__ */ fun(funABDict) };
}
export function delaySType(delayNABDict) {
  return { delay: ($proxy) => /* @__PURE__ */ delay(delayNABDict)("Proxy") };
}
const tellBoxEvidenceDict = /* @__PURE__ */ tellBox({});
const midBoxTellBoxEvidenceDict = /* @__PURE__ */ midBox(tellBoxEvidenceDict);
const otherBoxTellBoxEvidenceDict = /* @__PURE__ */ otherBox(tellBoxEvidenceDict);
export const funIntBox = { fun: ($int) => "Proxy" };
const delayZFunIntBoxDict = /* @__PURE__ */ delayZ(funIntBox);
const outerMidProxyBoxProxyBoxDict = /* @__PURE__ */ outerMidProxyProxy(midBoxTellBoxEvidenceDict);
const outerOtherProxyBoxProxyBoxDict = /* @__PURE__ */ outerOtherProxyProxy(otherBoxTellBoxEvidenceDict);
const delaySTypeDelayZFunIntBoxDict = /* @__PURE__ */ delaySType(delayZFunIntBoxDict);
const outerMidProxyBoxProxyBoxDictOuterMid = /* @__PURE__ */ outerMid(outerMidProxyBoxProxyBoxDict);
const outerOtherProxyBoxProxyBoxDictOuterOther = /* @__PURE__ */ outerOther(outerOtherProxyBoxProxyBoxDict);
const delaySSZIntDict = /* @__PURE__ */ delaySType(delaySTypeDelayZFunIntBoxDict);
export const soon = "Proxy";
export const late = "Proxy";
export const twoParents = ((p) => (q) => ({
  tag: "Four",
  _1: /* @__PURE__ */ outerMidProxyBoxProxyBoxDictOuterMid(p)(q),
  _2: /* @__PURE__ */ outerOtherProxyBoxProxyBoxDictOuterOther(p)(q),
  _3: /* @__PURE__ */ outerMidProxyBoxProxyBoxDictOuterMid(p)(q),
  _4: /* @__PURE__ */ outerOtherProxyBoxProxyBoxDictOuterOther(p)(q)
}))(/* @__PURE__ */ delay(delaySSZIntDict)(soon)(1 | 0))(/* @__PURE__ */ delay(/* @__PURE__ */ delaySType(/* @__PURE__ */ delaySType(/* @__PURE__ */ delaySType(/* @__PURE__ */ delaySType(/* @__PURE__ */ delaySType(/* @__PURE__ */ delaySType(/* @__PURE__ */ delaySType(/* @__PURE__ */ delaySType(delaySSZIntDict)))))))))(late)(2 | 0));
