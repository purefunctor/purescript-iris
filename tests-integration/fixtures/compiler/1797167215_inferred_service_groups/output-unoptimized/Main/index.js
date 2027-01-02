import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function combined(hasBundleClockLoggerServicesDict) {
  const effArgument = hasBundleClockLoggerServicesDict.service0;
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const environment$1 = environment;
        const first = effArgument.getService(environment$1);
        const effArgument$1 = hasBundleClockLoggerServicesDict.service1;
        const environment$2 = environment;
        const environment$3 = environment$2;
        const offset = effArgument$1.getService(environment$3);
        const effArgument$2 = hasBundleClockLoggerServicesDict.service0;
        const environment$4 = environment$2;
        const environment$5 = environment$4;
        const second = effArgument$2.getService(environment$5);
        const effArgument$3 = (first + offset | 0) + second | 0;
        const $result = effArgument$3;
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
export const run = (() => {
  const effArgument = Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Clock" })({})({})({ reflectSymbol: ($proxy) => "Main.Logger" })({})({}))(7 | 0)(31 | 0);
  const effArgument$1 = combined({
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
  return Iris_Effect_Eff.run($result);
})();
