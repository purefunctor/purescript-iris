import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
export function both(hasBundleFirstSecondServicesDict) {
  return { Has0: () => hasBundleFirstSecondServicesDict };
}
export function reading(bothServicesDict) {
  return (services) => {
    const Has0Dict = bothServicesDict.Has0();
    const $scrutinee = Has0Dict.service0.getService(services);
    const $scrutinee$1 = Has0Dict.service1.getService(services);
    const first = $scrutinee;
    const second = $scrutinee$1;
    return /* @__PURE__ */ Math.imul(first, 100 | 0) + second | 0;
  };
}
export const readingValue = (() => {
  const services = Iris_Effect_Environment_insertKey("Main.First")(3 | 0)(Iris_Effect_Environment_insertKey("Main.Second")(7 | 0)(Iris_Effect_Environment.none));
  const $scrutinee = services["Main.First"];
  const $scrutinee$1 = services["Main.Second"];
  const first = $scrutinee;
  const second = $scrutinee$1;
  return /* @__PURE__ */ Math.imul(first, 100 | 0) + second | 0;
})();
