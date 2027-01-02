import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function reading(hasBundleFirstSecondServicesDict) {
  return (services) => {
    const $scrutinee = hasBundleFirstSecondServicesDict.service0.getService(services);
    const $scrutinee$1 = hasBundleFirstSecondServicesDict.service1.getService(services);
    const first = $scrutinee;
    const second = $scrutinee$1;
    return /* @__PURE__ */ Math.imul(first, 100 | 0) + second | 0;
  };
}
export function inferred(hasBundleFirstSecondServicesDict) {
  return (services) => reading({
    service0: hasBundleFirstSecondServicesDict.service0,
    service1: hasBundleFirstSecondServicesDict.service1
  })(services);
}
export function ranked(hasShopServicesDict) {
  return (action) => action(hasShopServicesDict);
}
export function tagged(hasBundleFirstBundleTaggedDict) {
  return (services) => {
    const $scrutinee = hasBundleFirstBundleTaggedDict.service1.getService(services);
    const value = $scrutinee;
    return value;
  };
}
export const readingValue = reading({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Second"] }
})(Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.First" })({})({})({ reflectSymbol: ($proxy) => "Services.Second" })({})({}))(3 | 0)(7 | 0));
export const inferredValue = inferred({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Second"] }
})(Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.First" })({})({})({ reflectSymbol: ($proxy) => "Services.Second" })({})({}))(11 | 0)(13 | 0));
export const rankedValue = ranked({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Second"] }
})((hasBundleFirstSecondOtherDict) => reading(hasBundleFirstSecondOtherDict))(Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.Second" })({})({})({ reflectSymbol: ($proxy) => "Services.First" })({})({}))(2 | 0)(5 | 0));
export const taggedValue = tagged({
  service0: { getService: (environment) => environment["Services.First"] },
  service1: { getService: (environment$1) => environment$1["Services.Tagged"] },
  service2: { getService: (environment$2) => environment$2["Services.Second"] }
})(Iris_Effect_Environment.join(Iris_Effect_Environment.joinEnvironment1({})({ reflectSymbol: ($proxy) => "Services.First" })({})({}))(0 | 0)(Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Services.Second" })({})({})({ reflectSymbol: ($proxy) => "Services.Tagged" })({})({}))(0 | 0)("tagged")));
