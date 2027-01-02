import * as Data_Function from "../Data.Function/index.js";
import "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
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
              const environment$1 = environment;
              return {
                tag: "Bind",
                _1: effArgument(environment$1),
                _2: (first) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      const effArgument$1 = Iris_Effect_Eff.fork(wait);
                      const environment$2 = environment$1;
                      return {
                        tag: "Bind",
                        _1: effArgument$1(environment$2),
                        _2: (interrupted) => {
                          return {
                            tag: "Run",
                            _1: () => {
                              const effArgument$2 = Iris_Effect_Eff.fork(wait);
                              const environment$3 = environment$2;
                              return {
                                tag: "Bind",
                                _1: effArgument$2(environment$3),
                                _2: (last) => {
                                  return {
                                    tag: "Run",
                                    _1: () => {
                                      const effArgument$3 = Iris_Effect_Eff.kill(interrupted);
                                      const environment$4 = environment$3;
                                      return {
                                        tag: "Bind",
                                        _1: effArgument$3(environment$4),
                                        _2: ($unit) => {
                                          return {
                                            tag: "Run",
                                            _1: () => {
                                              const effArgument$4 = Iris_Effect_Deferred.complete(gate)(42 | 0);
                                              const environment$5 = environment$4;
                                              return {
                                                tag: "Bind",
                                                _1: effArgument$4(environment$5),
                                                _2: (won) => {
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const effArgument$5 = Iris_Effect_Deferred.complete(gate)(99 | 0);
                                                      const environment$6 = environment$5;
                                                      return {
                                                        tag: "Bind",
                                                        _1: effArgument$5(environment$6),
                                                        _2: (lost) => {
                                                          return {
                                                            tag: "Run",
                                                            _1: () => {
                                                              const effArgument$6 = Iris_Effect_Eff.await(interrupted);
                                                              const environment$7 = environment$6;
                                                              const environment$8 = environment$7;
                                                              return {
                                                                tag: "Bind",
                                                                _1: effArgument$6(environment$8),
                                                                _2: (section134) => {
                                                                  return {
                                                                    tag: "Run",
                                                                    _1: () => {
                                                                      const join = ($unit$1) => {
                                                                        const effArgument$7 = Iris_Effect_Eff.join(first);
                                                                        const environment$9 = environment$7;
                                                                        const $value = {
                                                                          tag: "Bind",
                                                                          _1: effArgument$7(environment$9),
                                                                          _2: (a) => {
                                                                            return {
                                                                              tag: "Run",
                                                                              _1: () => {
                                                                                const effArgument$8 = Iris_Effect_Eff.join(last);
                                                                                const environment$10 = environment$9;
                                                                                return {
                                                                                  tag: "Bind",
                                                                                  _1: effArgument$8(environment$10),
                                                                                  _2: (b) => {
                                                                                    return {
                                                                                      tag: "Run",
                                                                                      _1: () => {
                                                                                        const environment$11 = environment$10;
                                                                                        return {
                                                                                          tag: "Bind",
                                                                                          _1: wait(environment$11),
                                                                                          _2: (late) => {
                                                                                            const effArgument$9 = {
                                                                                              won,
                                                                                              lost,
                                                                                              first: a,
                                                                                              last: b,
                                                                                              late
                                                                                            };
                                                                                            const $result = effArgument$9;
                                                                                            return {
                                                                                              tag: "Pure",
                                                                                              _1: $result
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
                                                                      if (section134 === "Cancelled") {
                                                                        return join(Data_Unit.unit)();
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
    const setup = (environment) => {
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
                  const environment$1 = environment;
                  effArgument();
                  const effArgument$1 = Iris_Effect_Deferred.await(gate);
                  const wait = (environment$2) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        return {
                          tag: "Bind",
                          _1: effArgument$1(environment$2),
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
                  const effArgument$3 = Iris_Effect_Eff.fork(wait);
                  const environment$3 = environment$1;
                  return {
                    tag: "Bind",
                    _1: effArgument$3(environment$3),
                    _2: ($fiber) => wait(environment$3)
                  };
                }
              };
            }
          };
        }
      };
    };
    const $function = Iris_Effect_Eff.run(setup);
    const $action = $function(Data_Function.const(() => {
      return Data_Unit.unit;
    }));
    return () => {
      $action();
      return Data_Unit.unit;
    };
  };
}
