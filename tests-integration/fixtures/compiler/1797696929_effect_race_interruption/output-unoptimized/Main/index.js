import * as Control_Apply from "../Control.Apply/index.js";
import "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Concurrent from "../Iris.Effect.Concurrent/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Time from "../Iris.Effect.Time/index.js";
function observe(action) {
  return (report) => {
    const $action = Iris_Effect_Eff.run(action)((section93) => {
      if (section93 === "Cancelled") {
        return report("cancelled");
      }
      if (section93.tag === "Died") {
        return report(Effect_Exception.message(section93._1));
      }
      return report("unexpected");
    });
    return () => {
      $action();
      return Data_Unit.unit;
    };
  };
}
export function duringStartup(report) {
  const action = (environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: Iris_Effect_Deferred.new(environment),
          _2: (parent) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument$1 = Iris_Effect_Deferred.await(parent);
                const $result = (environment$1) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      return {
                        tag: "Bind",
                        _1: effArgument$1(environment$1),
                        _2: (self) => {
                          return {
                            tag: "Run",
                            _1: () => {
                              const effArgument$2 = Control_Apply.applySecond(Effect.applyEffect)(report("cleanup"))(Effect_Exception.throw("startup"));
                              const cleanup = (environment$2) => {
                                return {
                                  tag: "Run",
                                  _1: () => {
                                    const value = effArgument$2();
                                    return {
                                      tag: "Pure",
                                      _1: value
                                    };
                                  }
                                };
                              };
                              return Iris_Effect_Concurrent.race(Iris_Effect_Eff.finally(cleanup)(Iris_Effect_Time.sleep(6e4 | 0)))(Iris_Effect_Eff.kill(self))(environment$1);
                            }
                          };
                        }
                      };
                    }
                  };
                };
                const effArgument = Iris_Effect_Eff.fork($result);
                const environment$3 = environment;
                return {
                  tag: "Bind",
                  _1: effArgument(environment$3),
                  _2: (racer) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$3 = Iris_Effect_Deferred.complete(parent)(racer);
                        const environment$4 = environment$3;
                        return {
                          tag: "Bind",
                          _1: effArgument$3(environment$4),
                          _2: ($boolean) => Iris_Effect_Eff.join(racer)(environment$4)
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
  return observe(action)(report);
}
export const beforeResume = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ observe((environment) => {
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
                const effArgument = Iris_Effect_Deferred.await(gate);
                const effArgument$1 = Effect_Exception.throw("winner");
                const die = (environment$1) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      return {
                        tag: "Bind",
                        _1: effArgument(environment$1),
                        _2: (firstValue) => {
                          return {
                            tag: "Run",
                            _1: () => {
                              const secondValue = effArgument$1();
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
                const effArgument$2 = Iris_Effect_Eff.fork(Iris_Effect_Concurrent.race(die)(Iris_Effect_Time.sleep(6e4 | 0)));
                const environment$2 = environment;
                return {
                  tag: "Bind",
                  _1: effArgument$2(environment$2),
                  _2: (racer) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$3 = Iris_Effect_Deferred.complete(gate)(Data_Unit.unit);
                        const environment$3 = environment$2;
                        return {
                          tag: "Bind",
                          _1: effArgument$3(environment$3),
                          _2: ($boolean) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$4 = Iris_Effect_Deferred.await(gate);
                                const environment$4 = environment$3;
                                return {
                                  tag: "Bind",
                                  _1: effArgument$4(environment$4),
                                  _2: ($unit) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const effArgument$5 = Iris_Effect_Eff.kill(racer);
                                        const environment$5 = environment$4;
                                        return {
                                          tag: "Bind",
                                          _1: effArgument$5(environment$5),
                                          _2: ($unit$1) => Iris_Effect_Eff.join(racer)(environment$5)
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
})();
