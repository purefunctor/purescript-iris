import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
export function lookup(hasServiceServicesDict) {
  return hasServiceServicesDict.getService;
}
export function inferred(hasConsoleServicesDict) {
  return (environment) => /* @__PURE__ */ lookup(hasConsoleServicesDict)(environment);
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
export const inferredValue = Iris_Effect_Environment_insertKey("Services.Console")(37 | 0)(Iris_Effect_Environment.none)["Services.Console"];
export const multipleValue = /* @__PURE__ */ (() => {
  const environment = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Services.Console")(19 | 0)(Iris_Effect_Environment_insertKey("Services.Http")(23 | 0)(Iris_Effect_Environment.none));
  return {
    console: environment["Services.Console"],
    http: environment["Services.Http"]
  };
})();
export const delayedValue = (/* @__PURE__ */ Iris_Effect_Environment_insertKey("Services.Http")(4 | 0)(Iris_Effect_Environment_insertKey("Services.Console")(61 | 0)(Iris_Effect_Environment.none)))["Services.Console"];
