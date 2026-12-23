export const P = "P";
export const Proxy = "Proxy";
export function same(sameABDict) {
  return ($proxy) => "Proxy";
}
export function withUnion($p) {
  return ($function) => {
    return "Proxy";
  };
}
export function outerOutput(q) {
  return /* @__PURE__ */ same(same1)(withUnion(q)((unionRowRTDict) => ($p) => ($p$1) => /* @__PURE__ */ same(same1)("Proxy")));
}
export const same1 = {};
