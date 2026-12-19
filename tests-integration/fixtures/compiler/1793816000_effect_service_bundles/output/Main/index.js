import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function reading(hasBundleFirstSecondServicesDict) {
  return (services) => {
    const $scrutinee = hasBundleFirstSecondServicesDict.service0.getService(services);
    const $scrutinee$1 = hasBundleFirstSecondServicesDict.service1.getService(services);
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
    const $scrutinee = hasBundleFirstBundleTaggedDict.service1.getService(services);
    const value = $scrutinee;
    return value;
  };
}
export const readingValue = /* @__PURE__ */ reading({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Second"] }
})(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.First" })({})({})({ reflectSymbol: ($proxy) => "Services.Second" })({})({}))(3 | 0)(7 | 0));
export const inferredValue = /* @__PURE__ */ inferred({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Second"] }
})(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.First" })({})({})({ reflectSymbol: ($proxy) => "Services.Second" })({})({}))(11 | 0)(13 | 0));
export const rankedValue = /* @__PURE__ */ ranked({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Second"] }
})((hasBundleFirstSecondOtherDict) => /* @__PURE__ */ reading(hasBundleFirstSecondOtherDict))(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.Second" })({})({})({ reflectSymbol: ($proxy) => "Services.First" })({})({}))(2 | 0)(5 | 0));
export const taggedValue = /* @__PURE__ */ tagged({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Tagged"] },
  service2: { getService: (environment$2) => environment$2["Services.Second"] }
})(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.joinEnvironment1({})({ reflectSymbol: ($proxy) => "Services.First" })({})({}))(0 | 0)(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.Second" })({})({})({ reflectSymbol: ($proxy) => "Services.Tagged" })({})({}))(0 | 0)("tagged")));
