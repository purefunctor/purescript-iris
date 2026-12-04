import * as Data_Show from "../Data.Show/index.js";
export function readBoth(showIntDict) {
  return (services) => {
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
  };
}
export const aliased = /* @__PURE__ */ (() => {
  const dictionary = { getService: (environment) => environment.logger };
  const $result = /* @__PURE__ */ readBoth(Data_Show.showInt)({
    "Main.Logger": dictionary.getService,
    "Main.Clock": (environment$1) => environment$1.clock
  });
  return /* @__PURE__ */ $result(true);
})();
