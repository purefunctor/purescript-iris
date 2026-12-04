export function readBoth(services) {
  return ($a) => {
    const env = {
      logger: 31 | 0,
      clock: 7 | 0
    };
    const $scrutinee = services["Main.Logger"](env);
    const $scrutinee$1 = services["Main.Clock"](env);
    const logger = $scrutinee;
    const clock = $scrutinee$1;
    return logger - clock | 0;
  };
}
export const partial = /* @__PURE__ */ readBoth({
  "Main.Logger": (environment) => environment.logger,
  "Main.Clock": (environment$1) => environment$1.clock
})(true);
export const full = /* @__PURE__ */ readBoth({
  "Main.Logger": (environment) => environment.logger,
  "Main.Clock": (environment$1) => environment$1.clock
})(0 | 0);
