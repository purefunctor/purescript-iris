import * as $runtime from "../runtime.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Iris_Effect_Assembly from "../Iris.Effect.Assembly/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Pool from "../Pool/index.js";
function users(hasPoolServicesDict) {
  return (log) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const environment$1 = environment;
          const pool = hasPoolServicesDict.getService(environment$1);
          const effArgument = Pool.say(log)("users " + pool);
          const environment$2 = environment;
          return {
            tag: "Bind",
            _1: effArgument(environment$2),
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
          const environment$1 = environment;
          const pool = hasPoolServicesDict.getService(environment$1);
          const effArgument = Pool.say(log)("orders " + pool);
          const environment$2 = environment;
          return {
            tag: "Bind",
            _1: effArgument(environment$2),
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
          const environment$1 = environment;
          const fromUsers = effArgument.getService(environment$1);
          const effArgument$1 = hasBundleUsersOrdersServicesDict.service1;
          const environment$2 = environment;
          const environment$3 = environment$2;
          const fromOrders = effArgument$1.getService(environment$3);
          const effArgument$2 = fromUsers + ("+" + fromOrders);
          const $result = effArgument$2;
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
        return (log) => Iris_Effect_Assembly.discard(Iris_Effect_Assembly.parallel(Iris_Effect_Assembly.groupBoth(Iris_Effect_Assembly.groupEff({})({ reflectSymbol: ($proxy) => "Main.Users" })({}))(Iris_Effect_Assembly.groupEff({})({ reflectSymbol: ($proxy) => "Main.Orders" })({}))({}))({})({
          tag: "Both",
          _1: users(hasPoolServicesDict)(log),
          _2: orders(hasPoolServicesDict)(log)
        }))(($unit) => Iris_Effect_Assembly.service({})({ reflectSymbol: ($proxy) => "Main.Summary" })({})({})(summary({
          service0: { getService: (environment) => environment["Main.Users"] },
          service1: { getService: (environment$1) => environment$1["Main.Orders"] }
        })(log)));
      };
    };
  };
}
function app(log) {
  return Iris_Effect_Assembly.closed(Iris_Effect_Assembly.discard(Iris_Effect_Assembly.resource({})({ reflectSymbol: ($proxy) => "Pool.Pool" })({})({})(Pool.acquire(log))(Pool.release(log)))(($unit) => services({ getService: (environment) => environment["Pool.Pool"] })({})({})({})(log)));
}
function test(log) {
  return Iris_Effect_Assembly.closed(Iris_Effect_Assembly.discard(Iris_Effect_Assembly.provide({})({ reflectSymbol: ($proxy) => "Pool.Pool" })({})({})("mock"))(($unit) => services({ getService: (environment) => environment["Pool.Pool"] })({})({})({})(log)));
}
function use(hasSummaryServicesDict) {
  return (log) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const environment$1 = environment;
          const value = hasSummaryServicesDict.getService(environment$1);
          return Pool.say(log)("report " + value)(environment);
        }
      };
    };
  };
}
function program(log) {
  return Iris_Effect_Assembly.run(app(log))(use({ getService: (environment) => environment["Main.Summary"] })(log));
}
function testProgram(log) {
  return Iris_Effect_Assembly.run(test(log))(use({ getService: (environment) => environment["Main.Summary"] })(log));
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
function describeExit(section465) {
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
}
function runReported(reportEvent) {
  return (start) => {
    const $action = Iris_Effect_Eff.run(start(logTo(reportEvent)))((exit) => reportEvent(describeExit(exit)));
    return () => {
      $action();
      return Data_Unit.unit;
    };
  };
}
export function runProgram(reportEvent) {
  return runReported(reportEvent)(program);
}
export function runTestProgram(reportEvent) {
  return runReported(reportEvent)(testProgram);
}
