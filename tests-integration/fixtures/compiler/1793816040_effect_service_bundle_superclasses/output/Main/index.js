import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function both(hasBundleFirstSecondServicesDict) {
  return { Has0: () => hasBundleFirstSecondServicesDict };
}
export function reading(bothServicesDict) {
  return (services) => {
    const Has0Dict = /* @__PURE__ */ bothServicesDict.Has0();
    const $scrutinee = Has0Dict.service0.getService(services);
    const $scrutinee$1 = Has0Dict.service1.getService(services);
    const first = $scrutinee;
    const second = $scrutinee$1;
    return (first * (100 | 0) | 0) + second | 0;
  };
}
export const readingValue = /* @__PURE__ */ reading(/* @__PURE__ */ both({
  service0: { getService: (environment) => environment["Main.First"] },
  service1: { getService: (environment$1) => environment$1["Main.Second"] }
}))(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.First" })({})({})({ reflectSymbol: ($proxy) => "Main.Second" })({})({}))(3 | 0)(7 | 0));
