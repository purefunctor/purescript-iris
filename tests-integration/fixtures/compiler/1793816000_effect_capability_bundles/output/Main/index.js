export function reading(hasFirstServicesDict) {
  return (hasSecondServicesDict) => {
    return (services) => {
      const $scrutinee = hasFirstServicesDict.getService(services);
      const $scrutinee$1 = hasSecondServicesDict.getService(services);
      const first = $scrutinee;
      const second = $scrutinee$1;
      return (first * (100 | 0) | 0) + second | 0;
    };
  };
}
export function inferred(hasFirstServicesDict) {
  return (hasSecondServicesDict) => {
    return (services) => /* @__PURE__ */ reading(hasFirstServicesDict)(hasSecondServicesDict)(services);
  };
}
export function ranked(hasFirstServicesDict) {
  return (hasSecondServicesDict) => {
    return (action) => /* @__PURE__ */ action(hasFirstServicesDict)(hasSecondServicesDict);
  };
}
export function tagged(hasFirstServicesDict) {
  return (hasTaggedValueServicesDict) => {
    return (hasSecondServicesDict) => {
      return (services) => {
        const $scrutinee = hasTaggedValueServicesDict.getService(services);
        const value = $scrutinee;
        return value;
      };
    };
  };
}
export const readingValue = /* @__PURE__ */ reading({ getService: (environment) => environment.first })({ getService: (environment$1) => environment$1.second })({
  first: 3 | 0,
  second: 7 | 0
});
export const inferredValue = /* @__PURE__ */ inferred({ getService: (environment) => environment.red })({ getService: (environment$1) => environment$1.blue })({
  red: 11 | 0,
  blue: 13 | 0
});
export const rankedValue = /* @__PURE__ */ ranked({ getService: (environment) => environment.first })({ getService: (environment$1) => environment$1.second })((hasFirstOtherDict) => (hasSecondOtherDict) => /* @__PURE__ */ reading(hasFirstOtherDict)(hasSecondOtherDict))({
  second: 2 | 0,
  first: 5 | 0
});
export const taggedValue = /* @__PURE__ */ tagged({ getService: (environment) => environment.first })({ getService: (environment$1) => environment$1.tagged })({ getService: (environment$2) => environment$2.second })({
  first: 0 | 0,
  second: 0 | 0,
  tagged: "tagged"
});
