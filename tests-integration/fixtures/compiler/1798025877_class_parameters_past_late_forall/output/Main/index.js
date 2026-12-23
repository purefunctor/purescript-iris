export const Proxy = "Proxy";
export function leading(dictionary) {
  return dictionary.leading;
}
export function late(dictionary) {
  return dictionary.late;
}
export const leadingSymbolInt = { leading: (a) => ($proxy) => a };
export const useLeading = /* @__PURE__ */ leading(leadingSymbolInt)(1 | 0)("Proxy");
export const lateIntSymbol = {};
export const useLate = /* @__PURE__ */ late(lateIntSymbol)(1 | 0)("Proxy");
