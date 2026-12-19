import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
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
          const name = hasPoolServicesDict.getService(environment);
          const effArgument = name + ("#" + /* @__PURE__ */ showIntDictShow(bookId));
          const $result$1 = effArgument;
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
function live(hasBundlePoolMetricsServicesDict) {
  const effArgument = hasBundlePoolMetricsServicesDict.service0;
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const pool = effArgument.getService(environment);
        const metrics = hasBundlePoolMetricsServicesDict.service1.getService(environment);
        const services = /* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Pool" })({})({})({ reflectSymbol: ($proxy) => "Main.Metrics" })({})({}))(pool)(metrics);
        const $result$2 = { title: (bookId) => {
          const effArgument$1 = /* @__PURE__ */ record({ getService: (environment$1) => environment$1["Main.Metrics"] });
          return (environment$2) => {
            return {
              tag: "Run",
              _1: () => {
                return {
                  tag: "Bind",
                  _1: effArgument$1(services),
                  _2: ($unit) => /* @__PURE__ */ lookup({ getService: (environment$3) => environment$3["Main.Pool"] })(bookId)(services)
                };
              }
            };
          };
        } };
        const $result$1 = $result$2;
        const $result = $result$1;
        return {
          tag: "Pure",
          _1: $result
        };
      }
    };
  };
}
function title(hasCatalogueServicesDict) {
  return (bookId) => {
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const api = hasCatalogueServicesDict.getService(environment);
          return Iris_Effect_Eff.expand(api.title(bookId))(environment);
        }
      };
    };
  };
}
export function run(report) {
  return () => {
    const lookups = { value: 0 | 0 };
    const effArgument = /* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Pool" })({})({})({ reflectSymbol: ($proxy) => "Main.Metrics" })({})({}))("primary")(lookups);
    const effArgument$1 = /* @__PURE__ */ live({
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
                  const effArgument$2 = /* @__PURE__ */ Iris_Effect_Environment.join(/* @__PURE__ */ Iris_Effect_Environment.join1({})({ reflectSymbol: ($proxy) => "Main.Catalogue" })({})({})({ reflectSymbol: ($proxy) => "Main.Unrelated" })({})({}))(catalogue)(0 | 0);
                  const effArgument$3 = /* @__PURE__ */ title({ getService: (environment$3) => environment$3["Main.Catalogue"] })(1 | 0);
                  return {
                    tag: "Bind",
                    _1: effArgument$3(effArgument$2),
                    _2: (first) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$4 = /* @__PURE__ */ title({ getService: (environment$4) => environment$4["Main.Catalogue"] })(2 | 0);
                          return {
                            tag: "Bind",
                            _1: effArgument$4(effArgument$2),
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
    return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(program)(($exit) => {
      return () => {
        const count = lookups.value;
        return report("lookups " + /* @__PURE__ */ showIntDictShow(count))();
      };
    })))();
  };
}
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
