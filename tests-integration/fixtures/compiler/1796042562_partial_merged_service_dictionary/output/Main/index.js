import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function readBoth(hasLoggerServicesDict) {
  return (hasClockServicesDict) => {
    return ($a) => {
      const env = /* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Logger" })({})({})({ reflectSymbol: ($proxy) => "Main.Clock" })({})({}))(31 | 0)(7 | 0);
      const $scrutinee = hasLoggerServicesDict.getService(env);
      const $scrutinee$1 = hasClockServicesDict.getService(env);
      const logger = $scrutinee;
      const clock = $scrutinee$1;
      return logger - clock | 0;
    };
  };
}
export const partial = /* @__PURE__ */ (() => {
  const readClock = /* @__PURE__ */ readBoth({ getService: (environment) => environment["Main.Logger"] });
  return /* @__PURE__ */ readClock({ getService: (environment$1) => environment$1["Main.Clock"] })(true);
})();
export const full = /* @__PURE__ */ readBoth({ getService: (environment) => environment["Main.Logger"] })({ getService: (environment$1) => environment$1["Main.Clock"] })(0 | 0);
