import * as Data_Array from "../Data.Array/index.js";
import "../Data.Functor/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function sequenced(effects) {
  return Data_Array.foldl((action) => {
    return ($int) => {
      const effArgument = () => {
        const section133 = effects.value;
        const $value = section133 + (1 | 0) | 0;
        return effects.value = $value;
      };
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: action(environment),
              _2: (firstValue) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const secondValue = effArgument();
                    return {
                      tag: "Pure",
                      _1: secondValue
                    };
                  }
                };
              }
            };
          }
        };
      };
    };
  })((environment$1) => ({
    tag: "Pure",
    _1: 0 | 0
  }))(Data_Array.range(1 | 0)(1e5 | 0));
}
export function run(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (failure) => report("uncaught " + failure) })((environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: counted(environment),
          _2: (total) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument = report("total " + showIntDictShow(total));
                const environment$1 = environment;
                effArgument();
                const effArgument$1 = () => {
                  return { value: 0 | 0 };
                };
                const environment$2 = environment$1;
                const effects = effArgument$1();
                const effArgument$2 = sequenced(effects);
                const environment$3 = environment$2;
                return {
                  tag: "Bind",
                  _1: effArgument$2(environment$3),
                  _2: (last) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$3 = () => {
                          return effects.value;
                        };
                        const environment$4 = environment$3;
                        const performed = effArgument$3();
                        const effArgument$4 = report("effects " + (showIntDictShow(last) + (" " + showIntDictShow(performed))));
                        const environment$5 = environment$4;
                        effArgument$4();
                        const environment$6 = environment$5;
                        return {
                          tag: "Bind",
                          _1: mapped(environment$6),
                          _2: (mappedTotal) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$5 = report("mapped " + showIntDictShow(mappedTotal));
                                const environment$7 = environment$6;
                                effArgument$5();
                                const environment$8 = environment$7;
                                return {
                                  tag: "Bind",
                                  _1: applied(environment$8),
                                  _2: (appliedTotal) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const effArgument$6 = report("applied " + showIntDictShow(appliedTotal));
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
  });
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
const counted = (() => {
  return Data_Array.foldl((action) => {
    return ($int) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: action(environment),
              _2: (value) => {
                const effArgument = value + (1 | 0) | 0;
                const $result = effArgument;
                return {
                  tag: "Pure",
                  _1: $result
                };
              }
            };
          }
        };
      };
    };
  })((environment$1) => ({
    tag: "Pure",
    _1: 0 | 0
  }))(Data_Array.range(1 | 0)(1e5 | 0));
})();
const mapped = (() => {
  return Data_Array.foldl((action) => {
    return ($int) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: action(environment),
              _2: (mappedValue) => {
                const section177 = mappedValue;
                const $result = section177 + (1 | 0) | 0;
                return {
                  tag: "Pure",
                  _1: $result
                };
              }
            };
          }
        };
      };
    };
  })((environment$1) => ({
    tag: "Pure",
    _1: 0 | 0
  }))(Data_Array.range(1 | 0)(1e5 | 0));
})();
const applied = (() => {
  return Data_Array.foldl((action) => {
    return ($int) => {
      const effArgument = Data_Semiring.add(Data_Semiring.semiringInt);
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const environment$1 = environment;
            return {
              tag: "Bind",
              _1: action(environment$1),
              _2: (mappedValue) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const appliedFunction = effArgument(mappedValue);
                    const appliedArgument = 1 | 0;
                    return {
                      tag: "Pure",
                      _1: appliedFunction(appliedArgument)
                    };
                  }
                };
              }
            };
          }
        };
      };
    };
  })((environment$2) => ({
    tag: "Pure",
    _1: 0 | 0
  }))(Data_Array.range(1 | 0)(1e5 | 0));
})();
