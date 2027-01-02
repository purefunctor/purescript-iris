import * as $runtime from "../runtime.js";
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
            const now = hasClockServicesDict.getService(environment);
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
            const value = hasLabelValueServicesDict.getService(environment);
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
  const $result = (environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: {
            tag: "Run",
            _1: () => {
              const now = effArgument["Main.Clock"];
              const message = Data_Show_showIntImpl(now) + " first";
              return {
                tag: "Run",
                _1: () => {
                  const write$1 = effArgument["Logging.Logger"];
                  const $action = write$1(message);
                  const value = $action();
                  return {
                    tag: "Pure",
                    _1: value
                  };
                }
              };
            }
          },
          _2: ($unit) => {
            return {
              tag: "Run",
              _1: () => {
                const value$1 = effArgument["Main.Label"];
                let $result$1;
                $case: {
                  if (value$1 === true) {
                    $result$1 = "true";
                    break $case;
                  }
                  if (value$1 === false) {
                    $result$1 = "false";
                    break $case;
                  }
                  throw $runtime.patternFailure();
                }
                const message$1 = $result$1;
                return {
                  tag: "Run",
                  _1: () => {
                    const write$2 = effArgument["Logging.Logger"];
                    const $action$1 = write$2(message$1);
                    const value$2 = $action$1();
                    return {
                      tag: "Pure",
                      _1: value$2
                    };
                  }
                };
              }
            };
          }
        };
      }
    };
  };
  const $action$2 = $function($result);
  return () => {
    $action$2();
    return Data_Unit.unit;
  };
}
