import * as Data_Functor from "../Data.Functor/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
function greeting(hasNameServicesDict) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const name = hasNameServicesDict.getService(environment);
        const $result = "hello " + name;
        return {
          tag: "Pure",
          _1: $result
        };
      }
    };
  };
}
function say(report) {
  return (message) => {
    const effArgument = report(message);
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
function program(hasBundleNameCountServicesDict) {
  return (report) => {
    const effArgument = say(report)("start");
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: ($unit) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$1 = /* @__PURE__ */ greeting(hasBundleNameCountServicesDict.service0);
                  return {
                    tag: "Bind",
                    _1: effArgument$1(environment),
                    _2: (outer) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$2 = Iris_Effect_Environment_insertKey("Main.Name")("inner")(Iris_Effect_Environment.none);
                          const effArgument$3 = /* @__PURE__ */ greeting({ getService: (environment$1) => environment$1["Main.Name"] });
                          return {
                            tag: "Bind",
                            _1: effArgument$3(effArgument$2),
                            _2: (inner) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const service0Dict = hasBundleNameCountServicesDict.service0;
                                  const effArgument$4 = /* @__PURE__ */ Iris_Effect_Eff.local(service0Dict)({})(/* @__PURE__ */ $symbol("Main.Name"))((name) => name + "!")(/* @__PURE__ */ greeting(service0Dict));
                                  return {
                                    tag: "Bind",
                                    _1: effArgument$4(environment),
                                    _2: (local) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          const count = hasBundleNameCountServicesDict.service1.getService(environment);
                                          const effArgument$5 = /* @__PURE__ */ greeting(hasBundleNameCountServicesDict.service0);
                                          return {
                                            tag: "Bind",
                                            _1: effArgument$5(environment),
                                            _2: (mappedValue) => {
                                              return {
                                                tag: "Run",
                                                _1: () => {
                                                  const appliedArgument = Data_Show_showIntImpl(count);
                                                  const combined = mappedValue + (" & " + appliedArgument);
                                                  const message = outer + (", " + (inner + (", " + (local + (", " + combined)))));
                                                  const effArgument$6 = report(message);
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const value = effArgument$6();
                                                      return {
                                                        tag: "Pure",
                                                        _1: value
                                                      };
                                                    }
                                                  };
                                                }
                                              };
                                            }
                                          };
                                        }
                                      };
                                    }
                                  };
                                }
                              };
                            }
                          };
                        }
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
    return {
      tag: "Run",
      _1: () => {
        return effArgument$1(effArgument);
      }
    };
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
