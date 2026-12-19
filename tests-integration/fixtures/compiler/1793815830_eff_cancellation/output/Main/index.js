import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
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
function sleep(report) {
  return (milliseconds) => {
    return Iris_Effect_Eff.async((callback) => {
      const $action = setTimeout(milliseconds)(callback({
        tag: "Right",
        _1: Data_Unit.unit
      }));
      return () => {
        const identifier = $action();
        const effArgument = say(report)("canceler");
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
  };
}
function describe(section169) {
  if (section169.tag === "Succeeded") {
    return "succeeded";
  }
  if (section169.tag === "Failed") {
    const { _1: error } = section169;
    return "failed " + error;
  }
  if (section169 === "Cancelled") {
    return "cancelled";
  }
  if (section169.tag === "Died") {
    return "died";
  }
  throw new Error("Pattern match failure");
}
function program(report) {
  const $function = Iris_Effect_Eff.fork;
  const effArgument$1 = sleep(report)(1e3 | 0);
  const effArgument$2 = say(report)("woke");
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
  const effArgument = $function($result);
  return (environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument(environment$1),
          _2: (sleeping) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument$3 = say(report)("forked");
                return {
                  tag: "Bind",
                  _1: effArgument$3(environment$1),
                  _2: ($unit) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$4 = Iris_Effect_Eff.kill(sleeping);
                        return {
                          tag: "Bind",
                          _1: effArgument$4(environment$1),
                          _2: ($unit$1) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$5 = say(report)("killed");
                                return {
                                  tag: "Bind",
                                  _1: effArgument$5(environment$1),
                                  _2: ($unit$2) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const effArgument$6 = Iris_Effect_Eff.await(sleeping);
                                        return {
                                          tag: "Bind",
                                          _1: effArgument$6(environment$1),
                                          _2: (sleepingExit) => {
                                            return {
                                              tag: "Run",
                                              _1: () => {
                                                const effArgument$7 = say(report)("sleeping " + describe(sleepingExit));
                                                return {
                                                  tag: "Bind",
                                                  _1: effArgument$7(environment$1),
                                                  _2: ($unit$3) => {
                                                    return {
                                                      tag: "Run",
                                                      _1: () => {
                                                        const effArgument$8 = Iris_Effect_Eff.fork((environment$2) => ({
                                                          tag: "Pure",
                                                          _1: Data_Unit.unit
                                                        }));
                                                        return {
                                                          tag: "Bind",
                                                          _1: effArgument$8(environment$1),
                                                          _2: (finished) => {
                                                            return {
                                                              tag: "Run",
                                                              _1: () => {
                                                                const effArgument$9 = Iris_Effect_Eff.await(finished);
                                                                return {
                                                                  tag: "Bind",
                                                                  _1: effArgument$9(environment$1),
                                                                  _2: ($exit) => {
                                                                    return {
                                                                      tag: "Run",
                                                                      _1: () => {
                                                                        const effArgument$10 = Iris_Effect_Eff.kill(finished);
                                                                        return {
                                                                          tag: "Bind",
                                                                          _1: effArgument$10(environment$1),
                                                                          _2: ($unit$4) => {
                                                                            return {
                                                                              tag: "Run",
                                                                              _1: () => {
                                                                                const effArgument$11 = Iris_Effect_Eff.await(finished);
                                                                                return {
                                                                                  tag: "Bind",
                                                                                  _1: effArgument$11(environment$1),
                                                                                  _2: (finishedExit) => {
                                                                                    return {
                                                                                      tag: "Run",
                                                                                      _1: () => {
                                                                                        const effArgument$12 = say(report)("finished " + describe(finishedExit));
                                                                                        return {
                                                                                          tag: "Bind",
                                                                                          _1: effArgument$12(environment$1),
                                                                                          _2: ($unit$5) => {
                                                                                            return {
                                                                                              tag: "Run",
                                                                                              _1: () => {
                                                                                                const effArgument$13 = sleep(report)(20 | 0);
                                                                                                return {
                                                                                                  tag: "Bind",
                                                                                                  _1: effArgument$13(environment$1),
                                                                                                  _2: ($unit$6) => say(report)("done")(environment$1)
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
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(Iris_Effect_Environment.none)(program(report)));
}
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
