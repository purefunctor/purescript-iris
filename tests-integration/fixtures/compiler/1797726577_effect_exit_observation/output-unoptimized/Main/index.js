import * as $runtime from "../runtime.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function describe(section72) {
  if (section72.tag === "Died") {
    return Effect_Exception.message(section72._1);
  }
  if (section72 === "Cancelled") {
    return "cancelled";
  }
  if (section72.tag === "Succeeded") {
    return "done";
  }
  if (section72.tag === "Failed") {
    return section72._1;
  }
  throw $runtime.patternFailure();
}
function interrupt(wait) {
  return (another) => {
    return (report) => {
      const program = (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: Iris_Effect_Deferred.new(environment),
              _2: (gate) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const effArgument$1 = Iris_Effect_Deferred.await(gate);
                    const $result = (environment$1) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          return {
                            tag: "Bind",
                            _1: effArgument$1(environment$1),
                            _2: ($unit) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const effArgument$2 = Control_Apply.applySecond(Effect.applyEffect)(report("throw"))(Effect_Exception.throw("boom"));
                                  const value = effArgument$2();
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
                    };
                    const effArgument = Iris_Effect_Eff.fork($result);
                    const environment$2 = environment;
                    return {
                      tag: "Bind",
                      _1: effArgument(environment$2),
                      _2: (child) => {
                        return {
                          tag: "Run",
                          _1: () => {
                            const effArgument$3 = Iris_Effect_Eff.fork(wait(child));
                            const environment$3 = environment$2;
                            return {
                              tag: "Bind",
                              _1: effArgument$3(environment$3),
                              _2: (waiter) => {
                                return {
                                  tag: "Run",
                                  _1: () => {
                                    const $function = Data_Functor.void(Iris_Effect_Eff.functorEff);
                                    const effArgument$5 = Iris_Effect_Eff.await(child);
                                    const composeInner = (composeArgument) => {
                                      return report(describe(composeArgument));
                                    };
                                    const $result$1 = (environment$4) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          return {
                                            tag: "Bind",
                                            _1: effArgument$5(environment$4),
                                            _2: (composeArgument$1) => {
                                              return {
                                                tag: "Run",
                                                _1: () => {
                                                  const effArgument$6 = composeInner(composeArgument$1);
                                                  const value$1 = effArgument$6();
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
                                    };
                                    const effArgument$4 = $function(Iris_Effect_Eff.fork($result$1));
                                    const environment$5 = environment$3;
                                    const environment$6 = environment$5;
                                    const join = ($unit$1) => {
                                      const effArgument$7 = Iris_Effect_Deferred.complete(gate)(Data_Unit.unit);
                                      const environment$7 = environment$5;
                                      const $value = {
                                        tag: "Bind",
                                        _1: effArgument$7(environment$7),
                                        _2: ($boolean) => {
                                          return {
                                            tag: "Run",
                                            _1: () => {
                                              const effArgument$8 = Iris_Effect_Deferred.await(gate);
                                              const environment$8 = environment$7;
                                              return {
                                                tag: "Bind",
                                                _1: effArgument$8(environment$8),
                                                _2: ($unit$2) => {
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const effArgument$9 = Iris_Effect_Eff.kill(waiter);
                                                      const environment$9 = environment$8;
                                                      return {
                                                        tag: "Bind",
                                                        _1: effArgument$9(environment$9),
                                                        _2: ($unit$3) => {
                                                          return {
                                                            tag: "Run",
                                                            _1: () => {
                                                              const effArgument$10 = Iris_Effect_Eff.await(waiter);
                                                              const composeInner$1 = (composeArgument$2) => {
                                                                return report(describe(composeArgument$2));
                                                              };
                                                              const environment$10 = environment$9;
                                                              return {
                                                                tag: "Bind",
                                                                _1: effArgument$10(environment$10),
                                                                _2: (composeArgument$3) => {
                                                                  return {
                                                                    tag: "Run",
                                                                    _1: () => {
                                                                      const effArgument$11 = composeInner$1(composeArgument$3);
                                                                      const value$2 = effArgument$11();
                                                                      return {
                                                                        tag: "Pure",
                                                                        _1: value$2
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
                                      return () => {
                                        return $value;
                                      };
                                    };
                                    if (another) {
                                      return {
                                        tag: "Bind",
                                        _1: effArgument$4(environment$6),
                                        _2: (value$3) => ({
                                          tag: "Run",
                                          _1: () => join(value$3)()
                                        })
                                      };
                                    } else {
                                      return join(Data_Unit.unit)();
                                    }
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
      const $action = Iris_Effect_Eff.run(program)((composeArgument$4) => report(describe(composeArgument$4)));
      return () => {
        $action();
        return Data_Unit.unit;
      };
    };
  };
}
export const joinInterrupted = /* @__PURE__ */ interrupt(Iris_Effect_Eff.join);
export const awaitInterrupted = (() => {
  const composeOuter = Data_Functor.void(Iris_Effect_Eff.functorEff);
  const $result = (composeArgument) => composeOuter(Iris_Effect_Eff.await(composeArgument));
  return interrupt($result);
})();
