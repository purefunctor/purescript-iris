import * as Library from "../Library/index.js";
export function viaSuperclass(subADict) {
  return (value) => /* @__PURE__ */ Library.super(/* @__PURE__ */ subADict.Super0())(value);
}
export function viaSymbolSuperclass(symbolSubADict) {
  return (value) => /* @__PURE__ */ Library.symbolSuper(/* @__PURE__ */ symbolSubADict.SymbolSuper0())(value);
}
export const result = /* @__PURE__ */ viaSuperclass(/* @__PURE__ */ Library.subBox(Library.superInt))({
  tag: "Box",
  _1: 42 | 0
});
export const symbolResult = /* @__PURE__ */ viaSymbolSuperclass(Library.symbolSubInt)(43 | 0);
