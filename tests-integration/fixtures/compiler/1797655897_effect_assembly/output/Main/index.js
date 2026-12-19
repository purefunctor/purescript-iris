import * as Iris_Effect_Assembly from "../Iris.Effect.Assembly/index.js";
import * as Pool from "../Pool/index.js";
function users(hasPoolServicesDict) {
  return (log) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const pool = hasPoolServicesDict.getService(environment);
          const effArgument = Pool.say(log)("users " + pool);
          return {
            tag: "Bind",
            _1: effArgument(environment),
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
          const effArgument = Pool.say(log)("orders " + pool);
          return {
            tag: "Bind",
            _1: effArgument(environment),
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
function report(hasBundleUsersOrdersServicesDict) {
  return (log) => {
    const effArgument = hasBundleUsersOrdersServicesDict.service0;
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const fromUsers = effArgument.getService(environment);
          const fromOrders = hasBundleUsersOrdersServicesDict.service1.getService(environment);
          const $result$1 = fromUsers + ("+" + fromOrders);
          const $result = $result$1;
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
      return (freshReportServicesDict) => {
        return (log) => Iris_Effect_Assembly.discard(/* @__PURE__ */ Iris_Effect_Assembly.parallel(/* @__PURE__ */ Iris_Effect_Assembly.groupBoth(/* @__PURE__ */ Iris_Effect_Assembly.groupEff({})({ reflectSymbol: ($proxy) => "Main.Users" })({}))(/* @__PURE__ */ Iris_Effect_Assembly.groupEff({})({ reflectSymbol: ($proxy) => "Main.Orders" })({}))({}))({})({
          tag: "Both",
          _1: /* @__PURE__ */ users(hasPoolServicesDict)(log),
          _2: /* @__PURE__ */ orders(hasPoolServicesDict)(log)
        }))(($unit) => /* @__PURE__ */ Iris_Effect_Assembly.service({})({ reflectSymbol: ($proxy) => "Main.Report" })({})({})(/* @__PURE__ */ report({
          service0: { getService: (environment) => environment["Main.Users"] },
          service1: { getService: (environment$1) => environment$1["Main.Orders"] }
        })(log)));
      };
    };
  };
}
function app(log) {
  return Iris_Effect_Assembly.closed(Iris_Effect_Assembly.discard(/* @__PURE__ */ Iris_Effect_Assembly.resource({})({ reflectSymbol: ($proxy) => "Pool.Pool" })({})({})(Pool.acquire(log))(Pool.release(log)))(($unit) => /* @__PURE__ */ services({ getService: (environment) => environment["Pool.Pool"] })({})({})({})(log)));
}
function test(log) {
  return Iris_Effect_Assembly.closed(Iris_Effect_Assembly.discard(/* @__PURE__ */ Iris_Effect_Assembly.provide({})({ reflectSymbol: ($proxy) => "Pool.Pool" })({})({})("mock"))(($unit) => /* @__PURE__ */ services({ getService: (environment) => environment["Pool.Pool"] })({})({})({})(log)));
}
function use(hasReportServicesDict) {
  return (log) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const value = hasReportServicesDict.getService(environment);
          return Pool.say(log)("report " + value)(environment);
        }
      };
    };
  };
}
export function program(log) {
  return Iris_Effect_Assembly.run(app(log))(/* @__PURE__ */ use({ getService: (environment) => environment["Main.Report"] })(log));
}
export function testProgram(log) {
  return Iris_Effect_Assembly.run(test(log))(/* @__PURE__ */ use({ getService: (environment) => environment["Main.Report"] })(log));
}
