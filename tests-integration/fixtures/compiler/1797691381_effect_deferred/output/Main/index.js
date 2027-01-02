import "../Data.Function/index.js";
import "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
function waiters(environment) {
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
              const wait = Iris_Effect_Deferred.await(gate);
              const effArgument = Iris_Effect_Eff.fork(wait);
              return {
                tag: "Bind",
                _1: effArgument(environment),
                _2: (first) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      const effArgument$1 = Iris_Effect_Eff.fork(wait);
                      return {
                        tag: "Bind",
                        _1: effArgument$1(environment),
                        _2: (interrupted) => {
                          return {
                            tag: "Run",
                            _1: () => {
                              const effArgument$2 = Iris_Effect_Eff.fork(wait);
                              return {
                                tag: "Bind",
                                _1: effArgument$2(environment),
                                _2: (last) => {
                                  return {
                                    tag: "Run",
                                    _1: () => {
                                      const effArgument$3 = ($environment) => {
                                        return Iris_Effect_Fiber.killStep(interrupted);
                                      };
                                      return {
                                        tag: "Bind",
                                        _1: effArgument$3(environment),
                                        _2: ($unit) => {
                                          return {
                                            tag: "Run",
                                            _1: () => {
                                              const effArgument$4 = Iris_Effect_Deferred.complete(gate)(42 | 0);
                                              return {
                                                tag: "Bind",
                                                _1: effArgument$4(environment),
                                                _2: (won) => {
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const effArgument$5 = Iris_Effect_Deferred.complete(gate)(99 | 0);
                                                      return {
                                                        tag: "Bind",
                                                        _1: effArgument$5(environment),
                                                        _2: (lost) => {
                                                          return {
                                                            tag: "Run",
                                                            _1: () => {
                                                              const effArgument$6 = Iris_Effect_Eff.await(interrupted);
                                                              return {
                                                                tag: "Bind",
                                                                _1: effArgument$6(environment),
                                                                _2: (section134) => {
                                                                  return {
                                                                    tag: "Run",
                                                                    _1: () => {
                                                                      if (section134 === "Cancelled") {
                                                                        return (($unit$1) => {
                                                                          const effArgument$7 = Iris_Effect_Eff.join(first);
                                                                          const $value = {
                                                                            tag: "Bind",
                                                                            _1: effArgument$7(environment),
                                                                            _2: (a) => {
                                                                              return {
                                                                                tag: "Run",
                                                                                _1: () => {
                                                                                  const effArgument$8 = Iris_Effect_Eff.join(last);
                                                                                  return {
                                                                                    tag: "Bind",
                                                                                    _1: effArgument$8(environment),
                                                                                    _2: (b) => {
                                                                                      return {
                                                                                        tag: "Run",
                                                                                        _1: () => {
                                                                                          return {
                                                                                            tag: "Bind",
                                                                                            _1: wait(environment),
                                                                                            _2: (late) => ({
                                                                                              tag: "Pure",
                                                                                              _1: {
                                                                                                won,
                                                                                                lost,
                                                                                                first: a,
                                                                                                last: b,
                                                                                                late
                                                                                              }
                                                                                            })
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
                                                                        })(Data_Unit.unit)();
                                                                      }
                                                                      return {
                                                                        tag: "Throw",
                                                                        _1: "waiter survived"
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
export function run(report) {
  const $action = Iris_Effect_Eff.run(waiters)(report);
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
export function register(save) {
  return (report) => {
    const $function = Iris_Effect_Eff.run((environment) => {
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
                  const effArgument = save(Iris_Effect_Deferred.completeEffect(gate)(42 | 0));
                  effArgument();
                  const effArgument$1 = Iris_Effect_Deferred.await(gate);
                  const wait = (environment$1) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        return {
                          tag: "Bind",
                          _1: effArgument$1(environment$1),
                          _2: (composeArgument) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$2 = report(composeArgument);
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
                  return {
                    tag: "Bind",
                    _1: {
                      tag: "Fork",
                      _1: Iris_Effect_Fiber.deferStep(($unit) => wait(environment)),
                      _2: Control_Category.identity(Control_Category.categoryFn)
                    },
                    _2: ($fiber) => wait(environment)
                  };
                }
              };
            }
          };
        }
      };
    });
    const a = () => {
      return Data_Unit.unit;
    };
    const $result = ($b) => a;
    const $action = $function($result);
    return () => {
      $action();
      return Data_Unit.unit;
    };
  };
}
