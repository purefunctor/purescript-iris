import * as Lib from "../Lib/index.js";
export function unwrap(value) {
  if (value.tag === "A") {
    const { _1: inner } = value;
    return inner;
  }
  if (value === "Stop") {
    return "Stop";
  }
  throw new Error("Pattern match failure");
}
export function wrap(fields) {
  return {
    tag: "A",
    _1: fields.a
  };
}
export function useMember(cADict) {
  return (proxy) => /* @__PURE__ */ Lib.toA(cADict)(cADict)(proxy);
}
export const cTypeT = { toA: (cTDict) => ($proxy) => "Stop" };
export const useInstance = /* @__PURE__ */ useMember(cTypeT)("Proxy");
