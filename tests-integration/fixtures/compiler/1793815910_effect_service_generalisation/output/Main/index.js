import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function lookup(hasServiceServicesDict) {
  return hasServiceServicesDict.getService;
}
export function inferred(hasConsoleServicesDict) {
  return (environment) => {
    const $scrutinee = /* @__PURE__ */ lookup(hasConsoleServicesDict)(environment);
    const value = $scrutinee;
    return value;
  };
}
export function multiple(hasBundleHttpConsoleServicesDict) {
  return (environment) => ({
    console: /* @__PURE__ */ lookup(hasBundleHttpConsoleServicesDict.service1)(environment),
    http: /* @__PURE__ */ lookup(hasBundleHttpConsoleServicesDict.service0)(environment)
  });
}
export function delayed(hasConsoleServicesDict) {
  return /* @__PURE__ */ lookup(hasConsoleServicesDict);
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
export const inferredValue = /* @__PURE__ */ inferred({ getService: (environment) => environment["Services.Console"] })(/* @__PURE__ */ Iris_Effect_Environment.singleton({})(/* @__PURE__ */ $symbol("Services.Console"))({})(37 | 0));
export const multipleValue = /* @__PURE__ */ multiple({
  service0: { getService: (environment) => environment["Services.Http"] },
  service1: { getService: (environment$1) => environment$1["Services.Console"] }
})(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})(/* @__PURE__ */ $symbol("Services.Console"))({})({})(/* @__PURE__ */ $symbol("Services.Http"))({})({}))(19 | 0)(23 | 0));
export const delayedValue = /* @__PURE__ */ delayed({ getService: (environment) => environment["Services.Console"] })(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})(/* @__PURE__ */ $symbol("Services.Http"))({})({})(/* @__PURE__ */ $symbol("Services.Console"))({})({}))(4 | 0)(61 | 0));
