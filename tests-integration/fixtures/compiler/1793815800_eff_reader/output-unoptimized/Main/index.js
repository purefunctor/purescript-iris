import "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
function greeting(hasNameServicesDict) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const environment$1 = environment;
        const name = hasNameServicesDict.getService(environment$1);
        const effArgument = "hello " + name;
        const $result = effArgument;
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
                  const effArgument$1 = greeting(hasBundleNameCountServicesDict.service0);
                  const environment$1 = environment;
                  return {
                    tag: "Bind",
                    _1: effArgument$1(environment$1),
                    _2: (outer) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$2 = Iris_Effect_Environment.singleton({})({ reflectSymbol: ($proxy) => "Main.Name" })({})("inner");
                          const effArgument$3 = greeting({ getService: (environment$2) => environment$2["Main.Name"] });
                          const environment$3 = environment$1;
                          return {
                            tag: "Bind",
                            _1: effArgument$3(effArgument$2),
                            _2: (inner) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const service0Dict = hasBundleNameCountServicesDict.service0;
                                  const effArgument$4 = Iris_Effect_Eff.local(service0Dict)({})({ reflectSymbol: ($proxy) => "Main.Name" })((name) => name + "!")(greeting(service0Dict));
                                  const environment$4 = environment$3;
                                  return {
                                    tag: "Bind",
                                    _1: effArgument$4(environment$4),
                                    _2: (local) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          const effArgument$5 = hasBundleNameCountServicesDict.service1;
                                          const environment$5 = environment$4;
                                          const environment$6 = environment$5;
                                          const count = effArgument$5.getService(environment$6);
                                          const effArgument$6 = greeting(hasBundleNameCountServicesDict.service0);
                                          const effArgument$7 = Data_Show.show(Data_Show.showInt);
                                          const environment$7 = environment$5;
                                          const environment$8 = environment$7;
                                          const environment$9 = environment$8;
                                          return {
                                            tag: "Bind",
                                            _1: effArgument$6(environment$9),
                                            _2: (mappedValue) => {
                                              return {
                                                tag: "Run",
                                                _1: () => {
                                                  const appliedFunction = ((left) => (right) => left + (" & " + right))(mappedValue);
                                                  const mappedValue$1 = count;
                                                  const appliedArgument = effArgument$7(mappedValue$1);
                                                  const combined = appliedFunction(appliedArgument);
                                                  return say(report)(outer + (", " + (inner + (", " + (local + (", " + combined))))))(environment$7);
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
  const effArgument = Iris_Effect_Environment.join(Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Name" })({})({})({ reflectSymbol: ($proxy) => "Main.Count" })({})({}))("outer")(2 | 0);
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
