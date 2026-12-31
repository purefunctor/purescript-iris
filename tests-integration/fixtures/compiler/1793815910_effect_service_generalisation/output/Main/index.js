import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
export function lookup(hasServiceServicesDict) {
  return hasServiceServicesDict.getService;
}
export function inferred(hasConsoleServicesDict) {
  return (environment) => lookup(hasConsoleServicesDict)(environment);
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
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
export const inferredValue = Iris_Effect_Environment_insertKey("Services.Console")(37 | 0)(Iris_Effect_Environment.none)["Services.Console"];
export const multipleValue = (() => {
  const environment = Iris_Effect_Environment_insertKey("Services.Console")(19 | 0)(Iris_Effect_Environment_insertKey("Services.Http")(23 | 0)(Iris_Effect_Environment.none));
  return {
    console: environment["Services.Console"],
    http: environment["Services.Http"]
  };
})();
export const delayedValue = Iris_Effect_Environment_insertKey("Services.Http")(4 | 0)(Iris_Effect_Environment_insertKey("Services.Console")(61 | 0)(Iris_Effect_Environment.none))["Services.Console"];
