import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
export function reading(hasBundleFirstSecondServicesDict) {
  return (services) => {
    const getService = hasBundleFirstSecondServicesDict.service0.getService;
    const $scrutinee = getService(services);
    const getService$1 = hasBundleFirstSecondServicesDict.service1.getService;
    const $scrutinee$1 = getService$1(services);
    const first = $scrutinee;
    const second = $scrutinee$1;
    return (first * (100 | 0) | 0) + second | 0;
  };
}
export function inferred(hasBundleFirstSecondServicesDict) {
  return (services) => /* @__PURE__ */ reading({
    service0: hasBundleFirstSecondServicesDict.service0,
    service1: hasBundleFirstSecondServicesDict.service1
  })(services);
}
export function ranked(hasShopServicesDict) {
  return (action) => /* @__PURE__ */ action(hasShopServicesDict);
}
export function tagged(hasBundleFirstBundleTaggedDict) {
  return (services) => {
    const getService = hasBundleFirstBundleTaggedDict.service1.getService;
    const $scrutinee = getService(services);
    const value = $scrutinee;
    return value;
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
const $specialized_Iris_Effect_Environment_join1_0 = /* @__PURE__ */ Iris_Effect_Environment.join1({})(/* @__PURE__ */ $symbol("Services.First"))({})({})(/* @__PURE__ */ $symbol("Services.Second"))({})({});
export const readingValue = /* @__PURE__ */ reading({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Second"] }
})(/* @__PURE__ */ Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_0)(3 | 0)(7 | 0));
export const inferredValue = /* @__PURE__ */ inferred({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Second"] }
})(/* @__PURE__ */ Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_0)(11 | 0)(13 | 0));
export const rankedValue = /* @__PURE__ */ ranked({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Second"] }
})((hasBundleFirstSecondOtherDict) => /* @__PURE__ */ reading(hasBundleFirstSecondOtherDict))(/* @__PURE__ */ Iris_Effect_Environment_insertKey("Services.Second")(2 | 0)(Iris_Effect_Environment_insertKey("Services.First")(5 | 0)(Iris_Effect_Environment.none)));
export const taggedValue = /* @__PURE__ */ (() => {
  const environment = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Services.Second")(0 | 0)(Iris_Effect_Environment_insertKey("Services.Tagged")("tagged")(Iris_Effect_Environment.none));
  return (/* @__PURE__ */ Iris_Effect_Environment_insertKey("Services.First")(0 | 0)(environment))["Services.Tagged"];
})();
