import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
import * as $foreign from "./foreign.js";
function say(report, message) {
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
}
function sleep(report, label, milliseconds) {
  return Iris_Effect_Eff.async((callback) => {
    const $action = setTimeout(milliseconds)(callback({
      tag: "Right",
      _1: Data_Unit.unit
    }));
    return () => {
      const identifier = $action();
      const effArgument = say(report, "cancel " + label);
      const effArgument$1 = clearTimeout(identifier);
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument(environment),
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
    };
  });
}
function killed(report, label, body) {
  const effArgument = Iris_Effect_Eff.fork(body);
  return (environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument(environment),
          _2: (fiber) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument$1 = ($environment) => {
                  return Iris_Effect_Fiber.killStep(fiber);
                };
                return {
                  tag: "Bind",
                  _1: effArgument$1(environment),
                  _2: ($unit) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$2 = Iris_Effect_Eff.await(fiber);
                        return {
                          tag: "Bind",
                          _1: effArgument$2(environment),
                          _2: (exit) => {
                            return say(report, label + (" " + ((section177) => {
                              if (section177.tag === "Succeeded") {
                                return "succeeded";
                              }
                              if (section177.tag === "Failed") {
                                return "failed " + section177._1;
                              }
                              if (section177 === "Cancelled") {
                                return "cancelled";
                              }
                              if (section177.tag === "Died") {
                                return "died";
                              }
                              throw $runtime.patternFailure();
                            })(exit)))(environment);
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
}
export function run(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
    const effArgument$1 = sleep(report$1, "acquire", 10 | 0);
    const effArgument$2 = say(report$1, "acquired");
    const $result = (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument$1(environment),
            _2: (firstValue) => ({
              tag: "Bind",
              _1: effArgument$2(environment),
              _2: (secondValue) => ({
                tag: "Pure",
                _1: secondValue
              })
            })
          };
        }
      };
    };
    const effArgument = killed(report$1, "during acquire", Iris_Effect_Eff.bracket($result)(($unit) => say(report$1, "released"))(($unit$1) => say(report$1, "used")));
    return (environment$1) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment$1),
            _2: ($unit$2) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$3 = killed(report$1, "during use", Iris_Effect_Eff.bracket(say(report$1, "acquired"))(($unit$3) => {
                    const effArgument$4 = sleep(report$1, "release", 10 | 0);
                    const effArgument$5 = say(report$1, "released");
                    return (environment$2) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          return {
                            tag: "Bind",
                            _1: effArgument$4(environment$2),
                            _2: (firstValue$1) => ({
                              tag: "Bind",
                              _1: effArgument$5(environment$2),
                              _2: (secondValue$1) => ({
                                tag: "Pure",
                                _1: secondValue$1
                              })
                            })
                          };
                        }
                      };
                    };
                  })(($unit$4) => {
                    const effArgument$6 = sleep(report$1, "use", 1e3 | 0);
                    const effArgument$7 = say(report$1, "used");
                    return (environment$3) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          return {
                            tag: "Bind",
                            _1: effArgument$6(environment$3),
                            _2: (firstValue$2) => ({
                              tag: "Bind",
                              _1: effArgument$7(environment$3),
                              _2: (secondValue$2) => ({
                                tag: "Pure",
                                _1: secondValue$2
                              })
                            })
                          };
                        }
                      };
                    };
                  }));
                  return {
                    tag: "Bind",
                    _1: effArgument$3(environment$1),
                    _2: ($unit$5) => killed(report$1, "with failing release", Iris_Effect_Eff.bracket((environment$4) => ({
                      tag: "Pure",
                      _1: Data_Unit.unit
                    }))(($unit$6) => (environment$5) => ({
                      tag: "Throw",
                      _1: "release failure"
                    }))(($unit$7) => sleep(report$1, "use", 1e3 | 0)))(environment$1)
                  };
                }
              };
            }
          };
        }
      };
    };
  })(report));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
