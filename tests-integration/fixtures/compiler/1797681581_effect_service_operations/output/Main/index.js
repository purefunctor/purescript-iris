import "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
function record(hasMetricsServicesDict) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const lookups = hasMetricsServicesDict.getService(environment);
        const effArgument = () => {
          const section114 = lookups.value;
          const $value = section114 + (1 | 0) | 0;
          lookups.value = $value;
          return Data_Unit.unit;
        };
        const value = effArgument();
        return {
          tag: "Pure",
          _1: value
        };
      }
    };
  };
}
function lookup(hasPoolServicesDict) {
  return (bookId) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Pure",
            _1: hasPoolServicesDict.getService(environment) + ("#" + Data_Show_showIntImpl(bookId))
          };
        }
      };
    };
  };
}
function live(hasBundlePoolMetricsServicesDict) {
  const effArgument = hasBundlePoolMetricsServicesDict.service0;
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const pool = effArgument.getService(environment);
        const effArgument$1 = hasBundlePoolMetricsServicesDict.service1;
        const metrics = effArgument$1.getService(environment);
        const services = Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_1)(pool)(metrics);
        const $result = { title: (bookId) => {
          const effArgument$2 = record({ getService: (environment$1) => environment$1["Main.Metrics"] });
          return (environment$2) => {
            return {
              tag: "Run",
              _1: () => {
                return {
                  tag: "Bind",
                  _1: effArgument$2(services),
                  _2: ($unit) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        return {
                          tag: "Pure",
                          _1: services["Main.Pool"] + ("#" + Data_Show_showIntImpl(bookId))
                        };
                      }
                    };
                  }
                };
              }
            };
          };
        } };
        return {
          tag: "Pure",
          _1: $result
        };
      }
    };
  };
}
function title(hasCatalogueServicesDict) {
  return (bookId) => Iris_Effect_Eff.call(hasCatalogueServicesDict)((api) => api.title(bookId));
}
export function run(report) {
  return () => {
    const lookups = { value: 0 | 0 };
    const effArgument = Iris_Effect_Environment.join($specialized_Iris_Effect_Environment_join1_1)("primary")(lookups);
    const effArgument$1 = live({
      service0: { getService: (environment) => environment["Main.Pool"] },
      service1: { getService: (environment$1) => environment$1["Main.Metrics"] }
    });
    const program = (environment$2) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument$1(effArgument),
            _2: (catalogue) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$2 = Iris_Effect_Environment_insertKey("Main.Catalogue")(catalogue)(Iris_Effect_Environment_insertKey("Main.Unrelated")(0 | 0)(Iris_Effect_Environment.none));
                  return {
                    tag: "Bind",
                    _1: {
                      tag: "Run",
                      _1: () => {
                        const composeArgument = effArgument$2["Main.Catalogue"];
                        return Iris_Effect_Eff.expand(composeArgument.title(1 | 0))(effArgument$2);
                      }
                    },
                    _2: (first) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          return {
                            tag: "Bind",
                            _1: {
                              tag: "Run",
                              _1: () => {
                                const composeArgument$1 = effArgument$2["Main.Catalogue"];
                                return Iris_Effect_Eff.expand(composeArgument$1.title(2 | 0))(effArgument$2);
                              }
                            },
                            _2: (second) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const effArgument$3 = report(first + (" " + second));
                                  const value = effArgument$3();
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
    };
    const $action = Iris_Effect_Eff.run(program)(($exit) => {
      return () => {
        const count = lookups.value;
        return report("lookups " + Data_Show_showIntImpl(count))();
      };
    });
    $action();
    return Data_Unit.unit;
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
const $specialized_Iris_Effect_Environment_join1_1 = /* @__PURE__ */ Iris_Effect_Environment.join1({})(/* @__PURE__ */ $symbol("Main.Pool"))({})({})(/* @__PURE__ */ $symbol("Main.Metrics"))({})({});
