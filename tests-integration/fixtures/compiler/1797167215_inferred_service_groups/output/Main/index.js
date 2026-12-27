import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
function $Pure($value0) {
  return {
    tag: "Pure",
    _1: $value0
  };
}
function $Run($value0) {
  return {
    tag: "Run",
    _1: $value0
  };
}
export function combined(hasBundleClockLoggerServicesDict) {
  const effArgument = hasBundleClockLoggerServicesDict.service0;
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      const first = effArgument.getService(environment);
      const offset = hasBundleClockLoggerServicesDict.service1.getService(environment);
      const second = hasBundleClockLoggerServicesDict.service0.getService(environment);
      const $result$2 = (first + offset | 0) + second | 0;
      const $result$1 = $result$2;
      const $result = $result$1;
      return /* @__PURE__ */ $Pure($result);
    });
  };
}
export function separate(hasClockServicesDict) {
  return (hasTimeServicesDict) => {
    return {
      first: (environment) => {
        return /* @__PURE__ */ $Run(() => {
          return /* @__PURE__ */ $Pure(hasClockServicesDict.getService(environment));
        });
      },
      second: (environment$1) => {
        return /* @__PURE__ */ $Run(() => {
          return /* @__PURE__ */ $Pure(hasTimeServicesDict.getService(environment$1));
        });
      }
    };
  };
}
export const run = /* @__PURE__ */ (() => {
  const $function = Iris_Effect_Eff.run;
  const effArgument = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Clock")(7 | 0)(Iris_Effect_Environment_insertKey("Main.Logger")(31 | 0)(Iris_Effect_Environment.none));
  const $result = (environment) => {
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Run(() => {
        const first = effArgument["Main.Clock"];
        const offset = effArgument["Main.Logger"];
        const second = effArgument["Main.Clock"];
        const $result$3 = (first + offset | 0) + second | 0;
        const $result$2 = $result$3;
        const $result$1 = $result$2;
        return /* @__PURE__ */ $Pure($result$1);
      });
    });
  };
  return $function($result);
})();
