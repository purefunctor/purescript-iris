import "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import * as Logging from "../Logging/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
function handle(hasLoggerServicesDict) {
  return (hasClockServicesDict) => {
    return (request) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const getService = hasClockServicesDict.getService;
            const now = getService(environment);
            return Logging.logLine(hasLoggerServicesDict)(Data_Show_showIntImpl(now) + (" " + request))(environment);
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
            const getService = hasLabelValueServicesDict.getService;
            const value = getService(environment);
            return Logging.logLine(hasLoggerServicesDict)(Data_Show.show(showValueDict)(value))(environment);
          }
        };
      };
    };
  };
}
export function run(write) {
  const $function = Iris_Effect_Eff.launch({ onUncaught: write });
  const environment = Iris_Effect_Environment_insertKey("Logging.Logger")(write)(Iris_Effect_Environment_insertKey("Main.Label")(true)(Iris_Effect_Environment.none));
  const effArgument = Iris_Effect_Environment_insertKey("Main.Clock")(12 | 0)(environment);
  const effArgument$1 = handle({ getService: (environment$1) => environment$1["Logging.Logger"] })({ getService: (environment$2) => environment$2["Main.Clock"] })("first");
  const $result = (environment$3) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument$1(effArgument),
          _2: ($unit) => labelled(Data_Show.showBoolean)({ getService: (environment$4) => environment$4["Main.Label"] })({ getService: (environment$5) => environment$5["Logging.Logger"] })(effArgument)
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
