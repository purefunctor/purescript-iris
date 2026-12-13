import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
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
  const $function$1 = Iris_Effect_Eff.launch({ onUncaught: write })({
    clock: 12 | 0,
    log: write,
    label: true
  });
  const effArgument = /* @__PURE__ */ handle({ getService: (environment) => environment.log })({ getService: (environment$1) => environment$1.clock })("first");
  const $result = (environment$2) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument(environment$2),
          _2: ($unit) => /* @__PURE__ */ labelled(Data_Show.showBoolean)({ getService: (environment$3) => environment$3.label })({ getService: (environment$4) => environment$4.log })(environment$2)
        };
      }
    };
  };
  return /* @__PURE__ */ $function($function$1($result));
}
