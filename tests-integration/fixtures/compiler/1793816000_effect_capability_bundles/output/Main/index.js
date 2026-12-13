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
  service0: { getService: (environment) => environment.first },
  service1: { getService: (environment$1) => environment$1.second }
})({
  first: 3 | 0,
  second: 7 | 0
});
export const inferredValue = /* @__PURE__ */ inferred({
  service0: { getService: (environment) => environment.red },
  service1: { getService: (environment$1) => environment$1.blue }
})({
  red: 11 | 0,
  blue: 13 | 0
});
export const rankedValue = /* @__PURE__ */ ranked({
  service0: { getService: (environment) => environment.first },
  service1: { getService: (environment$1) => environment$1.second }
})((hasBundleFirstSecondOtherDict) => /* @__PURE__ */ reading(hasBundleFirstSecondOtherDict))({
  second: 2 | 0,
  first: 5 | 0
});
export const taggedValue = /* @__PURE__ */ tagged({
  service0: { getService: (environment) => environment.first },
  service1: { getService: (environment$1) => environment$1.tagged },
  service2: { getService: (environment$2) => environment$2.second }
})({
  first: 0 | 0,
  second: 0 | 0,
  tagged: "tagged"
});
