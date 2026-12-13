import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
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
function program(hasNameServicesDict) {
  return (hasCountServicesDict) => {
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
                    const effArgument$1 = /* @__PURE__ */ greeting(hasNameServicesDict);
                    return {
                      tag: "Bind",
                      _1: effArgument$1(environment),
                      _2: (outer) => {
                        return {
                          tag: "Run",
                          _1: () => {
                            const effArgument$2 = { renamed: "inner" };
                            const effArgument$3 = /* @__PURE__ */ greeting({ getService: (environment$1) => environment$1.renamed });
                            return {
                              tag: "Bind",
                              _1: effArgument$3(effArgument$2),
                              _2: (inner) => {
                                return {
                                  tag: "Run",
                                  _1: () => {
                                    const count = hasCountServicesDict.getService(environment);
                                    const effArgument$4 = /* @__PURE__ */ greeting(hasNameServicesDict);
                                    const effArgument$5 = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
                                    return {
                                      tag: "Bind",
                                      _1: effArgument$4(environment),
                                      _2: (mappedValue) => {
                                        return {
                                          tag: "Run",
                                          _1: () => {
                                            const appliedFunction = ((left) => (right) => left + (" & " + right))(mappedValue);
                                            const appliedArgument = effArgument$5(count);
                                            const combined = appliedFunction(appliedArgument);
                                            return say(report)(outer + (", " + (inner + (", " + combined))))(environment);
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
  };
}
export function run(report) {
  const action = /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: report })({
    name: "outer",
    count: 2 | 0
  })(/* @__PURE__ */ program({ getService: (environment) => environment.name })({ getService: (environment$1) => environment$1.count })(report)));
  const $action = report("built");
  return () => {
    const $unit = $action();
    const $unit$1 = action();
    return action();
  };
}
