import * as Record from "../Record/index.js";
export function visible(environment) {
  return environment.console;
}
export function delegated(hasHttpInputDict) {
  return (lacksInputDict) => {
    return hasHttpInputDict.getService;
  };
}
export function http(hasHttpServicesDict) {
  return hasHttpServicesDict.getService;
}
export function segment(hasHttpR1Dict) {
  return (lacksR1Dict) => {
    return (environment) => /* @__PURE__ */ http(hasHttpR1Dict)(/* @__PURE__ */ Record.insert({ reflectSymbol: ($proxy) => "console" })(lacksR1Dict)({})("Proxy")(1 | 0)(environment));
  };
}
export const closed = /* @__PURE__ */ segment({ getService: (environment) => environment.http })({})({ http: 2 | 0 });
export const fromTail = /* @__PURE__ */ delegated({ getService: (environment) => environment.http })({})({
  console: 3 | 0,
  http: 4 | 0
});
export const fromVisible = visible({
  console: 5 | 0,
  http: 6 | 0
});
