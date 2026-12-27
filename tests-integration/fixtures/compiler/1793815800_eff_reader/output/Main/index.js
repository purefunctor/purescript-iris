import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
function $Bind($value0, $value1) {
  return {
    tag: "Bind",
    _1: $value0,
    _2: $value1
  };
}
function $Run($value0) {
  return {
    tag: "Run",
    _1: $value0
  };
}
function greeting(hasNameServicesDict) {
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      const name = hasNameServicesDict.getService(environment);
      const $result = "hello " + name;
      return {
        tag: "Pure",
        _1: $result
      };
    });
  };
}
function program(hasBundleNameCountServicesDict) {
  return (report) => {
    const effArgument = ((report$1, message) => {
      const effArgument$1 = report$1(message);
      return (environment) => {
        return /* @__PURE__ */ $Run(() => {
          const value = effArgument$1();
          return {
            tag: "Pure",
            _1: value
          };
        });
      };
    })(report, "start");
    return (environment$1) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment$1), ($unit) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$2 = /* @__PURE__ */ greeting(hasBundleNameCountServicesDict.service0);
            return /* @__PURE__ */ $Bind(effArgument$2(environment$1), (outer) => {
              return /* @__PURE__ */ $Run(() => {
                const effArgument$3 = Iris_Effect_Environment_insertKey("Main.Name")("inner")(Iris_Effect_Environment.none);
                const effArgument$4 = /* @__PURE__ */ greeting({ getService: (environment$2) => environment$2["Main.Name"] });
                return /* @__PURE__ */ $Bind(effArgument$4(effArgument$3), (inner) => {
                  return /* @__PURE__ */ $Run(() => {
                    const service0Dict = hasBundleNameCountServicesDict.service0;
                    const effArgument$5 = /* @__PURE__ */ Iris_Effect_Eff.local(service0Dict)({})(/* @__PURE__ */ $symbol("Main.Name"))((name) => name + "!")(/* @__PURE__ */ greeting(service0Dict));
                    return /* @__PURE__ */ $Bind(effArgument$5(environment$1), (local) => {
                      return /* @__PURE__ */ $Run(() => {
                        const count = hasBundleNameCountServicesDict.service1.getService(environment$1);
                        const effArgument$6 = /* @__PURE__ */ greeting(hasBundleNameCountServicesDict.service0);
                        return /* @__PURE__ */ $Bind(effArgument$6(environment$1), (mappedValue) => {
                          return /* @__PURE__ */ $Run(() => {
                            const combined = mappedValue + (" & " + Data_Show_showIntImpl(count));
                            const effArgument$7 = report(outer + (", " + (inner + (", " + (local + (", " + combined))))));
                            return /* @__PURE__ */ $Run(() => {
                              const value$1 = effArgument$7();
                              return {
                                tag: "Pure",
                                _1: value$1
                              };
                            });
                          });
                        });
                      });
                    });
                  });
                });
              });
            });
          });
        });
      });
    };
  };
}
export function run(report) {
  const $function = Data_Functor.void(Effect.functorEffect);
  const $function$1 = Iris_Effect_Eff.launch({ onUncaught: report });
  const effArgument = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Name")("outer")(Iris_Effect_Environment_insertKey("Main.Count")(2 | 0)(Iris_Effect_Environment.none));
  const effArgument$1 = /* @__PURE__ */ program({
    service0: { getService: (environment) => environment["Main.Name"] },
    service1: { getService: (environment$1) => environment$1["Main.Count"] }
  })(report);
  const $result = (environment$2) => {
    return /* @__PURE__ */ $Run(() => {
      return effArgument$1(effArgument);
    });
  };
  const action = /* @__PURE__ */ $function($function$1($result));
  const $action = report("built");
  return () => {
    const $unit = $action();
    const $unit$1 = action();
    return action();
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
