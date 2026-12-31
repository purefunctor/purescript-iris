import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
export function combined(hasBundleClockLoggerServicesDict) {
  const effArgument = hasBundleClockLoggerServicesDict.service0;
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const getService = effArgument.getService;
        const first = getService(environment);
        const getService$1 = hasBundleClockLoggerServicesDict.service1.getService;
        const offset = getService$1(environment);
        const getService$2 = hasBundleClockLoggerServicesDict.service0.getService;
        const second = getService$2(environment);
        const $result$2 = (first + offset | 0) + second | 0;
        const $result$1 = $result$2;
        const $result = $result$1;
        return {
          tag: "Pure",
          _1: $result
        };
      }
    };
  };
}
export function separate(hasClockServicesDict) {
  return (hasTimeServicesDict) => {
    return {
      first: (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const getService = hasClockServicesDict.getService;
            return {
              tag: "Pure",
              _1: getService(environment)
            };
          }
        };
      },
      second: (environment$1) => {
        return {
          tag: "Run",
          _1: () => {
            const getService$1 = hasTimeServicesDict.getService;
            return {
              tag: "Pure",
              _1: getService$1(environment$1)
            };
          }
        };
      }
    };
  };
}
export const run = /* @__PURE__ */ (() => {
  const $function = Iris_Effect_Eff.run;
  const effArgument = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Clock")(7 | 0)(Iris_Effect_Environment_insertKey("Main.Logger")(31 | 0)(Iris_Effect_Environment.none));
  const $result = (environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Run",
          _1: () => {
            const first = effArgument["Main.Clock"];
            const offset = effArgument["Main.Logger"];
            const second = effArgument["Main.Clock"];
            const $result$3 = (first + offset | 0) + second | 0;
            const $result$2 = $result$3;
            const $result$1 = $result$2;
            return {
              tag: "Pure",
              _1: $result$1
            };
          }
        };
      }
    };
  };
  return $function($result);
})();
