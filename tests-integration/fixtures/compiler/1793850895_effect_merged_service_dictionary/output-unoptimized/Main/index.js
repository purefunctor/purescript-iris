import "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import * as Logging from "../Logging/index.js";
function handle(hasLoggerServicesDict) {
  return (hasClockServicesDict) => {
    return (request) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const environment$1 = environment;
            const now = hasClockServicesDict.getService(environment$1);
            return Logging.logLine(hasLoggerServicesDict)(Data_Show.show(Data_Show.showInt)(now) + (" " + request))(environment);
          }
        };
      };
    };
  };
}
function labelled(showValueDict) {
  return (hasLabelValueServicesDict) => {
    return (hasLoggerServicesDict) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const environment$1 = environment;
            const value = hasLabelValueServicesDict.getService(environment$1);
            return Logging.logLine(hasLoggerServicesDict)(Data_Show.show(showValueDict)(value))(environment);
          }
        };
      };
    };
  };
}
export function run(write) {
  const $function = Iris_Effect_Eff.launch({ onUncaught: write });
  const effArgument = Iris_Effect_Environment.join(Iris_Effect_Environment.joinEnvironment1({})({ reflectSymbol: ($proxy) => "Main.Clock" })({})({}))(12 | 0)(Iris_Effect_Environment.join(Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Logging.Logger" })({})({})({ reflectSymbol: ($proxy) => "Main.Label" })({})({}))(write)(true));
  const effArgument$1 = handle({ getService: (environment) => environment["Logging.Logger"] })({ getService: (environment$1) => environment$1["Main.Clock"] })("first");
  const $result = (environment$2) => {
    return {
      tag: "Run",
      _1: () => {
        const environment$3 = effArgument;
        return {
          tag: "Bind",
          _1: effArgument$1(environment$3),
          _2: ($unit) => labelled(Data_Show.showBoolean)({ getService: (environment$4) => environment$4["Main.Label"] })({ getService: (environment$5) => environment$5["Logging.Logger"] })(environment$3)
        };
      }
    };
  };
  const $action = $function($result);
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
