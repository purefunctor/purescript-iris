import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function lookup(hasServiceServicesDict) {
  return hasServiceServicesDict.getService;
}
export function inferred(hasConsoleServicesDict) {
  return (environment) => {
    const $scrutinee = lookup(hasConsoleServicesDict)(environment);
    const value = $scrutinee;
    return value;
  };
}
export function multiple(hasBundleHttpConsoleServicesDict) {
  return (environment) => ({
    console: lookup(hasBundleHttpConsoleServicesDict.service1)(environment),
    http: lookup(hasBundleHttpConsoleServicesDict.service0)(environment)
  });
}
export function delayed(hasConsoleServicesDict) {
  return lookup(hasConsoleServicesDict);
}
export const inferredValue = inferred({ getService: (environment) => environment["Services.Console"] })(Iris_Effect_Environment.singleton({})({ reflectSymbol: ($proxy) => "Services.Console" })({})(37 | 0));
export const multipleValue = multiple({
  service0: { getService: (environment) => environment["Services.Http"] },
  service1: { getService: (environment$1) => environment$1["Services.Console"] }
})(Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.Console" })({})({})({ reflectSymbol: ($proxy) => "Services.Http" })({})({}))(19 | 0)(23 | 0));
export const delayedValue = delayed({ getService: (environment) => environment["Services.Console"] })(Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.Http" })({})({})({ reflectSymbol: ($proxy) => "Services.Console" })({})({}))(4 | 0)(61 | 0));
