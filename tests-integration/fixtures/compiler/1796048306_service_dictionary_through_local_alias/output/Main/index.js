import * as Data_Show from "../Data.Show/index.js";
export function readBoth(showIntDict) {
  return (hasLoggerServicesDict) => {
    return (hasClockServicesDict) => {
      return ($a) => {
        const env = {
          logger: 31 | 0,
          clock: 7 | 0
        };
        const $scrutinee = hasLoggerServicesDict.getService(env);
        const $scrutinee$1 = hasClockServicesDict.getService(env);
        const logger = $scrutinee;
        const clock = $scrutinee$1;
        return logger - clock | 0;
      };
    };
  };
}
export const aliased = /* @__PURE__ */ readBoth(Data_Show.showInt)({ getService: (environment) => environment.logger })({ getService: (environment$1) => environment$1.clock })(true);
