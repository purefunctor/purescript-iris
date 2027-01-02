import * as $runtime from "../runtime.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Assembly from "../Iris.Effect.Assembly/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Pool from "../Pool/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
function users(hasPoolServicesDict) {
  return (log) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const pool = hasPoolServicesDict.getService(environment);
          const effArgument = log("users " + pool);
          return {
            tag: "Bind",
            _1: {
              tag: "Run",
              _1: () => {
                return effArgument(Iris_Effect_Environment.none);
              }
            },
            _2: ($unit) => ({
              tag: "Pure",
              _1: pool
            })
          };
        }
      };
    };
  };
}
function orders(hasPoolServicesDict) {
  return (log) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const pool = hasPoolServicesDict.getService(environment);
          const effArgument = log("orders " + pool);
          return {
            tag: "Bind",
            _1: {
              tag: "Run",
              _1: () => {
                return effArgument(Iris_Effect_Environment.none);
              }
            },
            _2: ($unit) => ({
              tag: "Pure",
              _1: pool
            })
          };
        }
      };
    };
  };
}
function summary(hasBundleUsersOrdersServicesDict) {
  return (log) => {
    const effArgument = hasBundleUsersOrdersServicesDict.service0;
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const fromUsers = effArgument.getService(environment);
          const effArgument$1 = hasBundleUsersOrdersServicesDict.service1;
          const fromOrders = effArgument$1.getService(environment);
          const $result = fromUsers + ("+" + fromOrders);
          return {
            tag: "Pure",
            _1: $result
          };
        }
      };
    };
  };
}
function services(hasPoolServicesDict) {
  return (freshOrdersServicesDict) => {
    return (freshUsersServicesDict) => {
      return (freshSummaryServicesDict) => {
        return (log) => {
          return Iris_Effect_Assembly.discard(Iris_Effect_Assembly.parallel(Iris_Effect_Assembly.groupBoth(Iris_Effect_Assembly.groupEff({})({ reflectSymbol: (arg) => "Main.Users" })({}))(Iris_Effect_Assembly.groupEff({})({ reflectSymbol: (arg$1) => "Main.Orders" })({}))({}))({})({
            tag: "Both",
            _1: users(hasPoolServicesDict)(log),
            _2: orders(hasPoolServicesDict)(log)
          }))(($unit) => {
            return (environment) => {
              return ($continue) => {
                return (environment$1) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      return {
                        tag: "Bind",
                        _1: {
                          tag: "Run",
                          _1: () => {
                            return {
                              tag: "Pure",
                              _1: environment["Main.Users"] + ("+" + environment["Main.Orders"])
                            };
                          }
                        },
                        _2: (value) => $continue(Iris_Effect_Environment_insertKey("Main.Summary")(value)(environment))(environment$1)
                      };
                    }
                  };
                };
              };
            };
          });
        };
      };
    };
  };
}
function use(hasSummaryServicesDict) {
  return (log) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const value = hasSummaryServicesDict.getService(environment);
          return Pool.say(log)("report " + value)(environment);
        }
      };
    };
  };
}
function program(log) {
  return Iris_Effect_Assembly.run(((log$1) => Iris_Effect_Assembly.discard(Iris_Effect_Assembly.resource({})({ reflectSymbol: (arg) => "Pool.Pool" })({})({})(Pool.acquire(log$1))(Pool.release(log$1)))(($unit) => services({ getService: (environment) => environment["Pool.Pool"] })({})({})({})(log$1)))(log))(use({ getService: (environment$1) => environment$1["Main.Summary"] })(log));
}
function testProgram(log) {
  return Iris_Effect_Assembly.run(((log$1) => Iris_Effect_Assembly.discard((environment) => ($continue) => $continue(Iris_Effect_Environment_insertKey("Pool.Pool")("mock")(environment)))(($unit) => services({ getService: (environment$1) => environment$1["Pool.Pool"] })({})({})({})(log$1)))(log))(use({ getService: (environment$2) => environment$2["Main.Summary"] })(log));
}
function logTo(reportEvent) {
  return (message) => {
    const effArgument = reportEvent(message);
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const value = effArgument();
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
    };
  };
}
function runReported(reportEvent, start) {
  const $action = Iris_Effect_Eff.run(start(logTo(reportEvent)))((exit) => {
    return reportEvent(((section465) => {
      if (section465.tag === "Succeeded") {
        return "Succeeded";
      }
      if (section465.tag === "Failed") {
        return "Failed";
      }
      if (section465 === "Cancelled") {
        return "Cancelled";
      }
      if (section465.tag === "Died") {
        return "Died";
      }
      throw $runtime.patternFailure();
    })(exit));
  });
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
export function runProgram(reportEvent) {
  return runReported(reportEvent, program);
}
export function runTestProgram(reportEvent) {
  return runReported(reportEvent, testProgram);
}
