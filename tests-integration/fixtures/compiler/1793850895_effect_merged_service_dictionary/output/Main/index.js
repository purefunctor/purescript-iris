import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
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
            const now = hasClockServicesDict.getService(environment);
            return /* @__PURE__ */ Logging.logLine(hasLoggerServicesDict)(/* @__PURE__ */ Data_Show.show(Data_Show.showInt)(now) + (" " + request))(environment);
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
            return /* @__PURE__ */ Logging.logLine(hasLoggerServicesDict)(/* @__PURE__ */ Data_Show.show(showValueDict)(value))(environment);
          }
        };
      };
    };
  };
}
export function run(write) {
  const $function = Data_Functor.void(Effect.functorEffect);
  const $function$1 = Iris_Effect_Eff.launch({ onUncaught: write });
  const effArgument = /* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.joinEnvironment1({})({ reflectSymbol: ($proxy) => "Main.Clock" })({})({}))(12 | 0)(/* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Logging.Logger" })({})({})({ reflectSymbol: ($proxy) => "Main.Label" })({})({}))(write)(true));
  const effArgument$1 = /* @__PURE__ */ handle({ getService: (environment) => environment["Logging.Logger"] })({ getService: (environment$1) => environment$1["Main.Clock"] })("first");
  const $result = (environment$2) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument$1(effArgument),
          _2: ($unit) => /* @__PURE__ */ labelled(Data_Show.showBoolean)({ getService: (environment$3) => environment$3["Main.Label"] })({ getService: (environment$4) => environment$4["Logging.Logger"] })(effArgument)
        };
      }
    };
  };
  return /* @__PURE__ */ $function($function$1($result));
}
