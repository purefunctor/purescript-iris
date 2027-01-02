import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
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
  return (services) => hasBundleFirstBundleTaggedDict.service1.getService(services);
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
const $specialized_Iris_Effect_Environment_join1_0 = /* @__PURE__ */ Iris_Effect_Environment.join1({})(/* @__PURE__ */ $symbol("Services.First"))({})({})(/* @__PURE__ */ $symbol("Services.Second"))({})({});
export const readingValue = (() => {
  return ((services) => {
    const $scrutinee = services["Services.First"];
    const $scrutinee$1 = services["Services.Second"];
    const first = $scrutinee;
    const second = $scrutinee$1;
    return /* @__PURE__ */ Math.imul(first, 100 | 0) + second | 0;
  })(Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_0)(3 | 0)(7 | 0));
})();
export const inferredValue = (() => {
  return ((services) => {
    const $scrutinee = services["Services.First"];
    const $scrutinee$1 = services["Services.Second"];
    const first = $scrutinee;
    const second = $scrutinee$1;
    return /* @__PURE__ */ Math.imul(first, 100 | 0) + second | 0;
  })(Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_0)(11 | 0)(13 | 0));
})();
export const rankedValue = (() => {
  const services = Iris_Effect_Environment_insertKey("Services.Second")(2 | 0)(Iris_Effect_Environment_insertKey("Services.First")(5 | 0)(Iris_Effect_Environment.none));
  const $scrutinee = services["Services.First"];
  const $scrutinee$1 = services["Services.Second"];
  const first = $scrutinee;
  const second = $scrutinee$1;
  return /* @__PURE__ */ Math.imul(first, 100 | 0) + second | 0;
})();
export const taggedValue = (() => {
  const environment = Iris_Effect_Environment_insertKey("Services.Second")(0 | 0)(Iris_Effect_Environment_insertKey("Services.Tagged")("tagged")(Iris_Effect_Environment.none));
  return Iris_Effect_Environment_insertKey("Services.First")(0 | 0)(environment)["Services.Tagged"];
})();
