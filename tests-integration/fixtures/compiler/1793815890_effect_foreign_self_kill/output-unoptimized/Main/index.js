import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
import * as $foreign from "./foreign.js";
function say(report) {
  return (message) => {
    const effArgument = report(message);
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const value = effArgument();
          return {
            tag: "Pure",
            _1: value
          };
        }
      };
    };
  };
}
function killSelf(fiber) {
  const $function = Iris_Effect_Fiber.killFiber(fiber);
  const $action = $function(() => {
    return Data_Unit.unit;
  });
  const effArgument = () => {
    $action();
    return Data_Unit.unit;
  };
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        const value = effArgument();
        return {
          tag: "Pure",
          _1: value
        };
      }
    };
  };
}
function withSelf(report) {
  return (body) => {
    const $function = Iris_Effect_Eff.launch({ onUncaught: (failure) => report("uncaught " + failure) });
    const effArgument = () => {
      return { value: "Nothing" };
    };
    const $result = (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const self = effArgument();
          const effArgument$2 = Iris_Effect_Eff.async((callback) => {
            const $action = later(callback({
              tag: "Right",
              _1: Data_Unit.unit
            }));
            return () => {
              $action();
              return (environment$1) => ({
                tag: "Pure",
                _1: Data_Unit.unit
              });
            };
          });
          const $result$1 = (environment$2) => {
            return {
              tag: "Run",
              _1: () => {
                return {
                  tag: "Bind",
                  _1: effArgument$2(environment$2),
                  _2: ($unit) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$3 = () => {
                          return self.value;
                        };
                        const environment$3 = environment$2;
                        const found = effArgument$3();
                        if (found.tag === "Just") {
                          const { _1: me } = found;
                          return body(me)(environment$3);
                        }
                        if (found === "Nothing") {
                          return say(report)("missing fiber")(environment$3);
                        }
                        throw $runtime.patternFailure();
                      }
                    };
                  }
                };
              }
            };
          };
          const effArgument$1 = Iris_Effect_Eff.fork($result$1);
          const environment$4 = environment;
          return {
            tag: "Bind",
            _1: effArgument$1(environment$4),
            _2: (fiber) => {
              return {
                tag: "Run",
                _1: () => {
                  const $value = {
                    tag: "Just",
                    _1: fiber
                  };
                  const effArgument$4 = () => {
                    self.value = $value;
                    return Data_Unit.unit;
                  };
                  const environment$5 = environment$4;
                  effArgument$4();
                  const effArgument$5 = Iris_Effect_Eff.await(fiber);
                  const environment$6 = environment$5;
                  return {
                    tag: "Bind",
                    _1: effArgument$5(environment$6),
                    _2: (exit) => {
                      const $function$1 = say(report);
                      let $result$2;
                      $case: {
                        if (exit.tag === "Succeeded") {
                          $result$2 = "succeeded";
                          break $case;
                        }
                        if (exit.tag === "Failed") {
                          $result$2 = "failed " + exit._1;
                          break $case;
                        }
                        if (exit === "Cancelled") {
                          $result$2 = "cancelled";
                          break $case;
                        }
                        if (exit.tag === "Died") {
                          $result$2 = "died";
                          break $case;
                        }
                        throw $runtime.patternFailure();
                      }
                      return $function$1($result$2)(environment$6);
                    }
                  };
                }
              };
            }
          };
        }
      };
    };
    const $action$1 = $function($result);
    return () => {
      $action$1();
      return Data_Unit.unit;
    };
  };
}
export function insideCatch(report) {
  return withSelf(report)((me) => {
    const effArgument = say(report)("before kill");
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const environment$1 = environment;
          return {
            tag: "Bind",
            _1: {
              tag: "Catch",
              _1: {
                tag: "Run",
                _1: () => {
                  const environment$2 = environment$1;
                  return {
                    tag: "Bind",
                    _1: effArgument(environment$2),
                    _2: ($unit) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$1 = killSelf(me);
                          const environment$3 = environment$2;
                          return {
                            tag: "Bind",
                            _1: effArgument$1(environment$3),
                            _2: ($unit$1) => say(report)("after kill")(environment$3)
                          };
                        }
                      };
                    }
                  };
                }
              },
              _2: (caughtError) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const failure = caughtError;
                    return say(report)("caught " + failure)(environment$1);
                  }
                };
              }
            },
            _2: ($unit$2) => say(report)("after catch")(environment)
          };
        }
      };
    };
  });
}
export function beforeImmediateCallback(report) {
  return withSelf(report)((me) => {
    const effArgument = say(report)("before kill");
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: ($unit) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$1 = killSelf(me);
                  const environment$1 = environment;
                  return {
                    tag: "Bind",
                    _1: effArgument$1(environment$1),
                    _2: ($unit$1) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$2 = Iris_Effect_Eff.async((callback) => {
                            const $action = callback({
                              tag: "Right",
                              _1: 5 | 0
                            });
                            return () => {
                              $action();
                              return (environment$2) => ({
                                tag: "Pure",
                                _1: Data_Unit.unit
                              });
                            };
                          });
                          const environment$3 = environment$1;
                          return {
                            tag: "Bind",
                            _1: effArgument$2(environment$3),
                            _2: (value) => say(report)("after callback " + Data_Show.show(Data_Show.showInt)(value))(environment$3)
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
  });
}
export function beforeSuspension(report) {
  return withSelf(report)((me) => {
    const effArgument = killSelf(me);
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: ($unit) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$1 = Iris_Effect_Eff.async(($function) => {
                    const $value = say(report)("canceler");
                    return () => {
                      return $value;
                    };
                  });
                  const environment$1 = environment;
                  return {
                    tag: "Bind",
                    _1: effArgument$1(environment$1),
                    _2: ($argument0) => say(report)("resumed")(environment$1)
                  };
                }
              };
            }
          };
        }
      };
    };
  });
}
const later = $foreign["later"];
