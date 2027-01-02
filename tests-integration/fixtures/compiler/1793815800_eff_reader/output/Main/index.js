import * as Data_Unit from "../Data.Unit/index.js";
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
function program(hasBundleNameCountServicesDict) {
  return (report) => {
    const effArgument = ((report$1, message) => {
      const effArgument$1 = report$1(message);
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const value = effArgument$1();
            return {
              tag: "Pure",
              _1: value
            };
          }
        };
      };
    })(report, "start");
    return (environment$1) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment$1),
            _2: ($unit) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$2 = greeting(hasBundleNameCountServicesDict.service0);
                  return {
                    tag: "Bind",
                    _1: effArgument$2(environment$1),
                    _2: (outer) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$3 = Iris_Effect_Environment_insertKey("Main.Name")("inner")(Iris_Effect_Environment.none);
                          return {
                            tag: "Bind",
                            _1: {
                              tag: "Run",
                              _1: () => {
                                return {
                                  tag: "Pure",
                                  _1: "hello " + effArgument$3["Main.Name"]
                                };
                              }
                            },
                            _2: (inner) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const service0Dict = hasBundleNameCountServicesDict.service0;
                                  const environment$2 = Iris_Effect_Environment_insertKey("Main.Name")(service0Dict.getService(environment$1) + "!")(environment$1);
                                  const $result = {
                                    tag: "Run",
                                    _1: () => {
                                      return {
                                        tag: "Pure",
                                        _1: "hello " + service0Dict.getService(environment$2)
                                      };
                                    }
                                  };
                                  return {
                                    tag: "Bind",
                                    _1: $result,
                                    _2: (local) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          const count = hasBundleNameCountServicesDict.service1.getService(environment$1);
                                          const hasNameServicesDict = hasBundleNameCountServicesDict.service0;
                                          return {
                                            tag: "Bind",
                                            _1: {
                                              tag: "Run",
                                              _1: () => {
                                                return {
                                                  tag: "Pure",
                                                  _1: "hello " + hasNameServicesDict.getService(environment$1)
                                                };
                                              }
                                            },
                                            _2: (mappedValue) => {
                                              return {
                                                tag: "Run",
                                                _1: () => {
                                                  const combined = mappedValue + (" & " + Data_Show_showIntImpl(count));
                                                  const effArgument$4 = report(outer + (", " + (inner + (", " + (local + (", " + combined))))));
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const value$1 = effArgument$4();
                                                      return {
                                                        tag: "Pure",
                                                        _1: value$1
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
  const $function = Iris_Effect_Eff.launch({ onUncaught: report });
  const effArgument = Iris_Effect_Environment_insertKey("Main.Name")("outer")(Iris_Effect_Environment_insertKey("Main.Count")(2 | 0)(Iris_Effect_Environment.none));
  const effArgument$1 = program({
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
  const $action = $function($result);
  const action = () => {
    $action();
    return Data_Unit.unit;
  };
  const $action$1 = report("built");
  return () => {
    $action$1();
    action();
    return action();
  };
}
