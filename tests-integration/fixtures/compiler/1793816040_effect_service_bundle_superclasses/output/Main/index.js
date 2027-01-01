import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
export function both(hasBundleFirstSecondServicesDict) {
  return { Has0: () => hasBundleFirstSecondServicesDict };
}
export function reading(bothServicesDict) {
  return (services) => {
    const Has0Dict = bothServicesDict.Has0();
    const getService = Has0Dict.service0.getService;
    const $scrutinee = getService(services);
    const getService$1 = Has0Dict.service1.getService;
    const $scrutinee$1 = getService$1(services);
    const first = $scrutinee;
    const second = $scrutinee$1;
    return /* @__PURE__ */ Math.imul(first, 100 | 0) + second | 0;
  };
}
export const readingValue = reading(both({
  service0: { getService: (environment) => environment["Main.First"] },
  service1: { getService: (environment$1) => environment$1["Main.Second"] }
}))(Iris_Effect_Environment_insertKey("Main.First")(3 | 0)(Iris_Effect_Environment_insertKey("Main.Second")(7 | 0)(Iris_Effect_Environment.none)));
