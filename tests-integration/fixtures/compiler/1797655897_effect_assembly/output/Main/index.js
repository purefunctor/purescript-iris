import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Assembly from "../Iris.Effect.Assembly/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Pool from "../Pool/index.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
import * as $runtime from "../runtime.js";
function $Pure($value0) {
  return {
    tag: "Pure",
    _1: $value0
  };
}
function $Run($value0) {
  return {
    tag: "Run",
    _1: $value0
  };
}
function users(hasPoolServicesDict) {
  return (log) => {
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        const pool = hasPoolServicesDict.getService(environment);
        const effArgument = Pool.say(log)("users " + pool);
        return {
          tag: "Bind",
          _1: effArgument(environment),
          _2: ($unit) => /* @__PURE__ */ $Pure(pool)
        };
      });
    };
  };
}
function orders(hasPoolServicesDict) {
  return (log) => {
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        const pool = hasPoolServicesDict.getService(environment);
        const effArgument = Pool.say(log)("orders " + pool);
        return {
          tag: "Bind",
          _1: effArgument(environment),
          _2: ($unit) => /* @__PURE__ */ $Pure(pool)
        };
      });
    };
  };
}
function summary(hasBundleUsersOrdersServicesDict) {
  return (log) => {
    const effArgument = hasBundleUsersOrdersServicesDict.service0;
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        const fromUsers = effArgument.getService(environment);
        const fromOrders = hasBundleUsersOrdersServicesDict.service1.getService(environment);
        const $result$1 = fromUsers + ("+" + fromOrders);
        const $result = $result$1;
        return /* @__PURE__ */ $Pure($result);
      });
    };
  };
}
function services(hasPoolServicesDict) {
  return (freshOrdersServicesDict) => {
    return (freshUsersServicesDict) => {
      return (freshSummaryServicesDict) => {
        return (log) => {
          return Iris_Effect_Assembly.discard(/* @__PURE__ */ Iris_Effect_Assembly.parallel(/* @__PURE__ */ Iris_Effect_Assembly.groupBoth(/* @__PURE__ */ Iris_Effect_Assembly.groupEff({})(/* @__PURE__ */ $symbol("Main.Users"))({}))(/* @__PURE__ */ Iris_Effect_Assembly.groupEff({})(/* @__PURE__ */ $symbol("Main.Orders"))({}))({}))({})({
            tag: "Both",
            _1: /* @__PURE__ */ users(hasPoolServicesDict)(log),
            _2: /* @__PURE__ */ orders(hasPoolServicesDict)(log)
          }))(($unit) => {
            return (environment) => {
              return ($continue) => {
                return (environment$1) => {
                  return /* @__PURE__ */ $Run(() => {
                    return {
                      tag: "Bind",
                      _1: /* @__PURE__ */ $Run(() => {
                        return /* @__PURE__ */ $Pure(environment["Main.Users"] + ("+" + environment["Main.Orders"]));
                      }),
                      _2: (value) => $continue(/* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Summary")(value)(environment))(environment$1)
                    };
                  });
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
      return /* @__PURE__ */ $Run(() => {
        const value = hasSummaryServicesDict.getService(environment);
        return Pool.say(log)("report " + value)(environment);
      });
    };
  };
}
function program(log) {
  return Iris_Effect_Assembly.run(((log$1) => Iris_Effect_Assembly.discard(/* @__PURE__ */ Iris_Effect_Assembly.resource({})(/* @__PURE__ */ $symbol("Pool.Pool"))({})({})(Pool.acquire(log$1))(Pool.release(log$1)))(($unit) => /* @__PURE__ */ services({ getService: (environment) => environment["Pool.Pool"] })({})({})({})(log$1)))(log))(/* @__PURE__ */ use({ getService: (environment$1) => environment$1["Main.Summary"] })(log));
}
function testProgram(log) {
  return Iris_Effect_Assembly.run(((log$1) => Iris_Effect_Assembly.discard((environment) => ($continue) => $continue(/* @__PURE__ */ Iris_Effect_Environment_insertKey("Pool.Pool")("mock")(environment)))(($unit) => /* @__PURE__ */ services({ getService: (environment$1) => environment$1["Pool.Pool"] })({})({})({})(log$1)))(log))(/* @__PURE__ */ use({ getService: (environment$2) => environment$2["Main.Summary"] })(log));
}
function logTo(reportEvent) {
  return (message) => {
    const effArgument = reportEvent(message);
    return (environment) => {
      return /* @__PURE__ */ $Run(() => {
        const value = effArgument();
        return /* @__PURE__ */ $Pure(value);
      });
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
    const $fiber = $action();
    return Data_Unit.unit;
  };
}
export function runProgram(reportEvent) {
  return runReported(reportEvent, program);
}
export function runTestProgram(reportEvent) {
  return runReported(reportEvent, testProgram);
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
