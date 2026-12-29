import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
export function readBoth(hasLoggerServicesDict) {
  return (hasClockServicesDict) => {
    return ($a) => {
      const env = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Logger")(31 | 0)(Iris_Effect_Environment_insertKey("Main.Clock")(7 | 0)(Iris_Effect_Environment.none));
      const getService = hasLoggerServicesDict.getService;
      const $scrutinee = getService(env);
      const getService$1 = hasClockServicesDict.getService;
      const $scrutinee$1 = getService$1(env);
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
