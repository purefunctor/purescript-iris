import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function combined(hasBundleClockLoggerServicesDict) {
  const effArgument = hasBundleClockLoggerServicesDict.service0;
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const first = effArgument.getService(environment);
        const offset = hasBundleClockLoggerServicesDict.service1.getService(environment);
        const second = hasBundleClockLoggerServicesDict.service0.getService(environment);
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
            return {
              tag: "Pure",
              _1: hasClockServicesDict.getService(environment)
            };
          }
        };
      },
      second: (environment$1) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Pure",
              _1: hasTimeServicesDict.getService(environment$1)
            };
          }
        };
      }
    };
  };
}
export const run = /* @__PURE__ */ (() => {
  const $function = Iris_Effect_Eff.run;
  const effArgument = /* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Clock" })({})({})({ reflectSymbol: ($proxy) => "Main.Logger" })({})({}))(7 | 0)(31 | 0);
  const effArgument$1 = /* @__PURE__ */ combined({
    service0: { getService: (environment) => environment["Main.Clock"] },
    service1: { getService: (environment$1) => environment$1["Main.Logger"] }
  });
  const $result = (environment$2) => {
    return {
      tag: "Run",
      _1: () => {
        return effArgument$1(effArgument);
      }
    };
  };
  return $function($result);
})();
