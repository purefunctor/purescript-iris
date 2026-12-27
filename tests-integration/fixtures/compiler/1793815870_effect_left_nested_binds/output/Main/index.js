import "../Data.Array/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { rangeImpl as Data_Array_rangeImpl } from "../Data.Array/foreign.js";
import { foldlArray as Data_Foldable_foldlArray } from "../Data.Foldable/foreign.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (failure) => report("uncaught " + failure) })((environment) => {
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
                const effArgument = report("total " + /* @__PURE__ */ Data_Show_showIntImpl(total));
                const $unit = effArgument();
                const effArgument$1 = () => {
                  return { value: 0 | 0 };
                };
                const effects = effArgument$1();
                const effArgument$2 = ((effects$1) => {
                  return Data_Foldable_foldlArray((action) => {
                    return ($int) => {
                      const effArgument$3 = () => {
                        const section133 = effects$1.value;
                        const $value = section133 + (1 | 0) | 0;
                        return effects$1.value = $value;
                      };
                      return (environment$1) => {
                        return {
                          tag: "Run",
                          _1: () => {
                            return {
                              tag: "Bind",
                              _1: action(environment$1),
                              _2: (firstValue) => {
                                return {
                                  tag: "Run",
                                  _1: () => {
                                    const secondValue = effArgument$3();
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
                  })((environment$2) => ({
                    tag: "Pure",
                    _1: 0 | 0
                  }))(Data_Array_rangeImpl(1 | 0, 1e5 | 0));
                })(effects);
                return {
                  tag: "Bind",
                  _1: effArgument$2(environment),
                  _2: (last) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$4 = () => {
                          return effects.value;
                        };
                        const performed = effArgument$4();
                        const effArgument$5 = report("effects " + (/* @__PURE__ */ Data_Show_showIntImpl(last) + (" " + /* @__PURE__ */ Data_Show_showIntImpl(performed))));
                        const $unit$1 = effArgument$5();
                        return {
                          tag: "Bind",
                          _1: mapped(environment),
                          _2: (mappedTotal) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$6 = report("mapped " + /* @__PURE__ */ Data_Show_showIntImpl(mappedTotal));
                                const $unit$2 = effArgument$6();
                                return {
                                  tag: "Bind",
                                  _1: applied(environment),
                                  _2: (appliedTotal) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const effArgument$7 = report("applied " + /* @__PURE__ */ Data_Show_showIntImpl(appliedTotal));
                                        const value = effArgument$7();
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
  }));
}
const showIntDictShow = Data_Show_showIntImpl;
const counted = /* @__PURE__ */ (() => {
  return Data_Foldable_foldlArray((action) => {
    return ($int) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: action(environment),
              _2: (value) => ({
                tag: "Pure",
                _1: value + (1 | 0) | 0
              })
            };
          }
        };
      };
    };
  })((environment$1) => ({
    tag: "Pure",
    _1: 0 | 0
  }))(Data_Array_rangeImpl(1 | 0, 1e5 | 0));
})();
const mapped = /* @__PURE__ */ (() => {
  return Data_Foldable_foldlArray((action) => {
    return ($int) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: action(environment),
              _2: (mappedValue) => ({
                tag: "Pure",
                _1: mappedValue + (1 | 0) | 0
              })
            };
          }
        };
      };
    };
  })((environment$1) => ({
    tag: "Pure",
    _1: 0 | 0
  }))(Data_Array_rangeImpl(1 | 0, 1e5 | 0));
})();
const applied = /* @__PURE__ */ (() => {
  return Data_Foldable_foldlArray((action) => {
    return ($int) => {
      const effArgument = /* @__PURE__ */ Data_Semiring.add(Data_Semiring.semiringInt);
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: action(environment),
              _2: (mappedValue) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const appliedFunction = effArgument(mappedValue);
                    return {
                      tag: "Pure",
                      _1: appliedFunction(1 | 0)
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
  }))(Data_Array_rangeImpl(1 | 0, 1e5 | 0));
})();
