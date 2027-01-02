import "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
function record(hasMetricsServicesDict) {
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const environment$1 = environment;
        const lookups = hasMetricsServicesDict.getService(environment$1);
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
          const environment$1 = environment;
          const name = hasPoolServicesDict.getService(environment$1);
          const effArgument = name + ("#" + showIntDictShow(bookId));
          const $result = effArgument;
          return {
            tag: "Pure",
            _1: $result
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
        const environment$1 = environment;
        const pool = effArgument.getService(environment$1);
        const effArgument$1 = hasBundlePoolMetricsServicesDict.service1;
        const environment$2 = environment;
        const environment$3 = environment$2;
        const metrics = effArgument$1.getService(environment$3);
        const services = Iris_Effect_Environment.join(Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Pool" })({})({})({ reflectSymbol: ($proxy) => "Main.Metrics" })({})({}))(pool)(metrics);
        const effArgument$2 = { title: (bookId) => {
          const effArgument$3 = record({ getService: (environment$4) => environment$4["Main.Metrics"] });
          return (environment$5) => {
            return {
              tag: "Run",
              _1: () => {
                const environment$6 = services;
                return {
                  tag: "Bind",
                  _1: effArgument$3(environment$6),
                  _2: ($unit) => lookup({ getService: (environment$7) => environment$7["Main.Pool"] })(bookId)(environment$6)
                };
              }
            };
          };
        } };
        const $result = effArgument$2;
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
    const effArgument = Iris_Effect_Environment.join(Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Pool" })({})({})({ reflectSymbol: ($proxy) => "Main.Metrics" })({})({}))("primary")(lookups);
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
                  const effArgument$2 = Iris_Effect_Environment.join(Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Catalogue" })({})({})({ reflectSymbol: ($proxy) => "Main.Unrelated" })({})({}))(catalogue)(0 | 0);
                  const effArgument$3 = title({ getService: (environment$3) => environment$3["Main.Catalogue"] })(1 | 0);
                  const environment$4 = effArgument$2;
                  return {
                    tag: "Bind",
                    _1: effArgument$3(environment$4),
                    _2: (first) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$4 = title({ getService: (environment$5) => environment$5["Main.Catalogue"] })(2 | 0);
                          const environment$6 = environment$4;
                          return {
                            tag: "Bind",
                            _1: effArgument$4(environment$6),
                            _2: (second) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const effArgument$5 = report(first + (" " + second));
                                  const value = effArgument$5();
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
        return report("lookups " + showIntDictShow(count))();
      };
    });
    $action();
    return Data_Unit.unit;
  };
}
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
