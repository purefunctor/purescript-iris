import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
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
          const section123 = lookups.value;
          const $value = section123 + (1 | 0) | 0;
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
          const $result = name + ("#" + /* @__PURE__ */ Data_Show_showIntImpl(bookId));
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
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: {
            tag: "Pure",
            _1: environment
          },
          _2: (mappedValue) => ({
            tag: "Pure",
            _1: mappedValue
          })
        };
      }
    };
  };
}
function title(hasCatalogueServicesDict) {
  return (bookId) => {
    const $function = Iris_Effect_Eff.within(hasCatalogueServicesDict)(newtypeCatalogueEnvironmentServices);
    const effArgument = /* @__PURE__ */ record({ getService: (environment) => environment["Main.Metrics"] });
    const $result = (environment$1) => {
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
                  return {
                    tag: "Pure",
                    _1: environment$1["Main.Pool"] + ("#" + /* @__PURE__ */ Data_Show_showIntImpl(bookId))
                  };
                }
              };
            }
          };
        }
      };
    };
    return /* @__PURE__ */ $function($result);
  };
}
export function run(report) {
  return () => {
    const lookups = { value: 0 | 0 };
    const environment = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Metrics")(lookups)(Iris_Effect_Environment_insertKey("Main.Unrelated")(0 | 0)(Iris_Effect_Environment.none));
    const effArgument = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Pool")("primary")(environment);
    const effArgument$1 = (environment$1) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: {
              tag: "Pure",
              _1: environment$1
            },
            _2: (mappedValue) => ({
              tag: "Pure",
              _1: mappedValue
            })
          };
        }
      };
    };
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
                  const effArgument$2 = /* @__PURE__ */ Iris_Effect_Environment_insertKey("Main.Catalogue")(catalogue)(Iris_Effect_Environment_insertKey("Main.Pool")("shadow")(Iris_Effect_Environment.none));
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
        return report("lookups " + /* @__PURE__ */ Data_Show_showIntImpl(count))();
      };
    })))();
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
const showIntDictShow = Data_Show_showIntImpl;
export const newtypeCatalogueEnvironmentServices = { Coercible0: () => ({}) };
