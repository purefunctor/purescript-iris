import * as Data_Show from "../Data.Show/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
export function readBoth(showIntDict) {
  return (hasLoggerServicesDict) => {
    return (hasClockServicesDict) => {
      return ($a) => {
        const env = Iris_Effect_Environment.join(Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Logger" })({})({})({ reflectSymbol: ($proxy) => "Main.Clock" })({})({}))(31 | 0)(7 | 0);
        const $scrutinee = hasLoggerServicesDict.getService(env);
        const $scrutinee$1 = hasClockServicesDict.getService(env);
        const logger = $scrutinee;
        const clock = $scrutinee$1;
        return logger - clock | 0;
      };
    };
  };
}
export const aliased = (() => {
  const h = readBoth;
  return h(Data_Show.showInt)({ getService: (environment) => environment["Main.Logger"] })({ getService: (environment$1) => environment$1["Main.Clock"] })(true);
})();
