export const Proxy = "Proxy";
export function value(dictionary) {
  return dictionary.value;
}
export function sameNames(cFunctionDict) {
  return /* @__PURE__ */ value(cFunctionDict)("Proxy");
}
export function renamed(cFunctionDict) {
  return /* @__PURE__ */ value(cFunctionDict)("Proxy");
}
export function shadowed(cFunctionDict) {
  return /* @__PURE__ */ value(cFunctionDict)("Proxy");
}
export function constrained(cFunctionDict) {
  return /* @__PURE__ */ value(cFunctionDict)("Proxy");
}
export function nestedInRecord(cRecordRowDict) {
  return /* @__PURE__ */ value(cRecordRowDict)("Proxy");
}
