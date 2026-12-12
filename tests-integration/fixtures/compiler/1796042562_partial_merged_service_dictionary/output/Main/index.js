export function readBoth(hasLoggerServicesDict) {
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
}
export const partial = /* @__PURE__ */ (() => {
  const readClock = /* @__PURE__ */ readBoth({ getService: (environment) => environment.logger });
  return /* @__PURE__ */ readClock({ getService: (environment$1) => environment$1.clock })(true);
})();
export const full = /* @__PURE__ */ readBoth({ getService: (environment) => environment.logger })({ getService: (environment$1) => environment$1.clock })(0 | 0);
