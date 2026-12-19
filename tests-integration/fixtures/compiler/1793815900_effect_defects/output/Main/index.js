import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import * as $foreign from "./foreign.js";
function delay(milliseconds) {
  return Iris_Effect_Eff.async((callback) => {
    const $action = setTimeout(milliseconds)(callback({
      tag: "Right",
      _1: Data_Unit.unit
    }));
    return () => {
      const identifier = $action();
      const effArgument = clearTimeout(identifier);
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
  });
}
function describe(section154) {
  if (section154.tag === "Succeeded") {
    return "succeeded";
  }
  if (section154.tag === "Failed") {
    const { _1: error } = section154;
    return "failed " + error;
  }
  if (section154 === "Cancelled") {
    return "cancelled";
  }
  if (section154.tag === "Died") {
    const { _1: defect } = section154;
    return "died " + Effect_Exception.message(defect);
  }
  throw new Error("Pattern match failure");
}
function outcome(report) {
  return (label) => {
    return (program$1) => {
      const effArgument = Iris_Effect_Eff.fork(program$1);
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
                    const effArgument$1 = Iris_Effect_Eff.await(fiber);
                    return {
                      tag: "Bind",
                      _1: effArgument$1(environment),
                      _2: (exit) => {
                        return {
                          tag: "Run",
                          _1: () => {
                            const effArgument$2 = report(label + (": " + describe(exit)));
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
              }
            };
          }
        };
      };
    };
  };
}
function program(report) {
  const say = (message) => {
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
  const $function = Iris_Effect_Eff.fork;
  const $function$1 = Iris_Effect_Eff.finally(say("released"));
  const effArgument$2 = boom("boom");
  const $result = (environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        const value$1 = effArgument$2();
        return {
          tag: "Pure",
          _1: value$1
        };
      }
    };
  };
  const effArgument$1 = $function($function$1($result));
  return (environment$2) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument$1(environment$2),
          _2: (dying) => {
            return {
              tag: "Run",
              _1: () => {
                const $function$2 = Iris_Effect_Eff.fork;
                const effArgument$4 = delay(10 | 0);
                const effArgument$5 = say("sibling completed");
                const $result$1 = (environment$3) => {
                  return {
                    tag: "Run",
                    _1: () => {
                      return {
                        tag: "Bind",
                        _1: effArgument$4(environment$3),
                        _2: (firstValue) => ({
                          tag: "Bind",
                          _1: effArgument$5(environment$3),
                          _2: (secondValue) => ({
                            tag: "Pure",
                            _1: secondValue
                          })
                        })
                      };
                    }
                  };
                };
                const effArgument$3 = $function$2($result$1);
                return {
                  tag: "Bind",
                  _1: effArgument$3(environment$2),
                  _2: (other) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$6 = outcome(report)("await")(Iris_Effect_Eff.join(dying));
                        return {
                          tag: "Bind",
                          _1: effArgument$6(environment$2),
                          _2: ($unit) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$7 = Iris_Effect_Eff.await(other);
                                return {
                                  tag: "Bind",
                                  _1: effArgument$7(environment$2),
                                  _2: ($exit) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const $function$3 = outcome(report)("attempt");
                                        const effArgument$9 = Iris_Effect_Eff.join(dying);
                                        const $result$2 = (environment$4) => {
                                          return {
                                            tag: "Run",
                                            _1: () => {
                                              return {
                                                tag: "Catch",
                                                _1: {
                                                  tag: "Bind",
                                                  _1: effArgument$9(environment$4),
                                                  _2: (attemptValue) => ({
                                                    tag: "Pure",
                                                    _1: {
                                                      tag: "Right",
                                                      _1: attemptValue
                                                    }
                                                  })
                                                },
                                                _2: (caughtError) => ({
                                                  tag: "Pure",
                                                  _1: {
                                                    tag: "Left",
                                                    _1: caughtError
                                                  }
                                                })
                                              };
                                            }
                                          };
                                        };
                                        const effArgument$8 = $function$3($result$2);
                                        return {
                                          tag: "Bind",
                                          _1: effArgument$8(environment$2),
                                          _2: ($unit$1) => {
                                            return {
                                              tag: "Run",
                                              _1: () => {
                                                const $function$4 = outcome(report)("cleanup over typed");
                                                const $function$5 = Iris_Effect_Eff.finally;
                                                const effArgument$11 = boom("cleanup");
                                                const $result$3 = (environment$5) => {
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const value$2 = effArgument$11();
                                                      return {
                                                        tag: "Pure",
                                                        _1: value$2
                                                      };
                                                    }
                                                  };
                                                };
                                                const effArgument$10 = $function$4($function$5($result$3)((environment$6) => ({
                                                  tag: "Throw",
                                                  _1: "typed"
                                                })));
                                                return {
                                                  tag: "Bind",
                                                  _1: effArgument$10(environment$2),
                                                  _2: ($unit$2) => {
                                                    return {
                                                      tag: "Run",
                                                      _1: () => {
                                                        const $function$6 = outcome(report)("body over cleanup");
                                                        const $function$7 = Iris_Effect_Eff.finally;
                                                        const effArgument$13 = boom("cleanup");
                                                        const $result$4 = (environment$7) => {
                                                          return {
                                                            tag: "Run",
                                                            _1: () => {
                                                              const value$3 = effArgument$13();
                                                              return {
                                                                tag: "Pure",
                                                                _1: value$3
                                                              };
                                                            }
                                                          };
                                                        };
                                                        const $function$8 = $function$7($result$4);
                                                        const effArgument$14 = boom("body");
                                                        const $result$5 = (environment$8) => {
                                                          return {
                                                            tag: "Run",
                                                            _1: () => {
                                                              const value$4 = effArgument$14();
                                                              return {
                                                                tag: "Pure",
                                                                _1: value$4
                                                              };
                                                            }
                                                          };
                                                        };
                                                        const effArgument$12 = $function$6($function$8($result$5));
                                                        return {
                                                          tag: "Bind",
                                                          _1: effArgument$12(environment$2),
                                                          _2: ($unit$3) => {
                                                            return {
                                                              tag: "Run",
                                                              _1: () => {
                                                                const $function$9 = Iris_Effect_Eff.fork;
                                                                const $function$10 = Iris_Effect_Eff.finally;
                                                                const effArgument$16 = boom("finalizer");
                                                                const $result$6 = (environment$9) => {
                                                                  return {
                                                                    tag: "Run",
                                                                    _1: () => {
                                                                      const value$5 = effArgument$16();
                                                                      return {
                                                                        tag: "Pure",
                                                                        _1: value$5
                                                                      };
                                                                    }
                                                                  };
                                                                };
                                                                const effArgument$15 = $function$9($function$10($result$6)(delay(1e3 | 0)));
                                                                return {
                                                                  tag: "Bind",
                                                                  _1: effArgument$15(environment$2),
                                                                  _2: (killed) => {
                                                                    return {
                                                                      tag: "Run",
                                                                      _1: () => {
                                                                        const effArgument$17 = Iris_Effect_Eff.kill(killed);
                                                                        return {
                                                                          tag: "Bind",
                                                                          _1: effArgument$17(environment$2),
                                                                          _2: ($unit$4) => {
                                                                            return {
                                                                              tag: "Run",
                                                                              _1: () => {
                                                                                const effArgument$18 = Iris_Effect_Eff.await(killed);
                                                                                return {
                                                                                  tag: "Bind",
                                                                                  _1: effArgument$18(environment$2),
                                                                                  _2: (killedExit) => {
                                                                                    return {
                                                                                      tag: "Run",
                                                                                      _1: () => {
                                                                                        const effArgument$19 = say("kill with failing finalizer: " + describe(killedExit));
                                                                                        return {
                                                                                          tag: "Bind",
                                                                                          _1: effArgument$19(environment$2),
                                                                                          _2: ($unit$5) => {
                                                                                            return {
                                                                                              tag: "Run",
                                                                                              _1: () => {
                                                                                                const effArgument$20 = outcome(report)("null")((environment$10) => {
                                                                                                  return {
                                                                                                    tag: "Run",
                                                                                                    _1: () => {
                                                                                                      const value$6 = throwNull();
                                                                                                      return {
                                                                                                        tag: "Pure",
                                                                                                        _1: value$6
                                                                                                      };
                                                                                                    }
                                                                                                  };
                                                                                                });
                                                                                                return {
                                                                                                  tag: "Bind",
                                                                                                  _1: effArgument$20(environment$2),
                                                                                                  _2: ($unit$6) => {
                                                                                                    return {
                                                                                                      tag: "Run",
                                                                                                      _1: () => {
                                                                                                        const effArgument$21 = outcome(report)("hostile")((environment$11) => {
                                                                                                          return {
                                                                                                            tag: "Run",
                                                                                                            _1: () => {
                                                                                                              const value$7 = throwHostile();
                                                                                                              return {
                                                                                                                tag: "Pure",
                                                                                                                _1: value$7
                                                                                                              };
                                                                                                            }
                                                                                                          };
                                                                                                        });
                                                                                                        return {
                                                                                                          tag: "Bind",
                                                                                                          _1: effArgument$21(environment$2),
                                                                                                          _2: ($unit$7) => say("parent continues")(environment$2)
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
          }
        };
      }
    };
  };
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(Iris_Effect_Environment.none)(program(report)));
}
export function launchDefect(report) {
  const $function = Data_Functor.void(Effect.functorEffect);
  const $function$1 = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(Iris_Effect_Environment.none);
  const effArgument = boom("root");
  const $result = (environment) => {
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
  return /* @__PURE__ */ $function($function$1($result));
}
const boom = $foreign["boom"];
const throwNull = $foreign["throwNull"];
const throwHostile = $foreign["throwHostile"];
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
