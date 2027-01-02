import * as $runtime from "../runtime.js";
import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Semigroup/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import "../Effect.Exception.Unsafe/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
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
function die(defect) {
  const effArgument = boom(defect);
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
function describe(section200) {
  if (section200.tag === "Succeeded") {
    return "succeeded";
  }
  if (section200.tag === "Failed") {
    return "failed " + section200._1;
  }
  if (section200 === "Cancelled") {
    return "cancelled";
  }
  if (section200.tag === "Died") {
    return "died " + Effect_Exception.message(section200._1);
  }
  throw $runtime.patternFailure();
}
function describeAwaited(section258) {
  if (section258.tag === "Succeeded") {
    return "awaited " + describe(section258._1);
  }
  const exit = section258;
  return describe(exit);
}
function ignoreExit($exit) {
  return () => {
    return Data_Unit.unit;
  };
}
function reportUncaught(report) {
  return (error) => {
    return report("uncaught " + error);
  };
}
function outcome(report, label, program) {
  const effArgument = Iris_Effect_Eff.fork(program);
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
}
export function run(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
    const say = (text) => {
      const effArgument = report$1(text);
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
    const effArgument$1 = Iris_Effect_Eff.fork(Iris_Effect_Eff.finally(say("released"))(die("boom")));
    return (environment$1) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument$1(environment$1),
            _2: (dying) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$3 = delay(10 | 0);
                  const effArgument$4 = say("sibling completed");
                  const $result = (environment$2) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        return {
                          tag: "Bind",
                          _1: effArgument$3(environment$2),
                          _2: (firstValue) => ({
                            tag: "Bind",
                            _1: effArgument$4(environment$2),
                            _2: (secondValue) => ({
                              tag: "Pure",
                              _1: secondValue
                            })
                          })
                        };
                      }
                    };
                  };
                  const effArgument$2 = Iris_Effect_Eff.fork($result);
                  return {
                    tag: "Bind",
                    _1: effArgument$2(environment$1),
                    _2: (other) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$5 = outcome(report$1, "await", Iris_Effect_Eff.join(dying));
                          return {
                            tag: "Bind",
                            _1: effArgument$5(environment$1),
                            _2: ($unit) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const effArgument$6 = Iris_Effect_Eff.await(other);
                                  return {
                                    tag: "Bind",
                                    _1: effArgument$6(environment$1),
                                    _2: ($exit) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          const effArgument$8 = Iris_Effect_Eff.join(dying);
                                          const $result$1 = (environment$3) => {
                                            return {
                                              tag: "Run",
                                              _1: () => {
                                                return {
                                                  tag: "Catch",
                                                  _1: {
                                                    tag: "Bind",
                                                    _1: effArgument$8(environment$3),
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
                                          const effArgument$7 = outcome(report$1, "attempt", $result$1);
                                          return {
                                            tag: "Bind",
                                            _1: effArgument$7(environment$1),
                                            _2: ($unit$1) => {
                                              return {
                                                tag: "Run",
                                                _1: () => {
                                                  const effArgument$9 = outcome(report$1, "cleanup over typed", Iris_Effect_Eff.finally(die("cleanup"))((environment$4) => ({
                                                    tag: "Throw",
                                                    _1: "typed"
                                                  })));
                                                  return {
                                                    tag: "Bind",
                                                    _1: effArgument$9(environment$1),
                                                    _2: ($unit$2) => {
                                                      return {
                                                        tag: "Run",
                                                        _1: () => {
                                                          const effArgument$10 = outcome(report$1, "body over cleanup", Iris_Effect_Eff.finally(die("cleanup"))(die("body")));
                                                          return {
                                                            tag: "Bind",
                                                            _1: effArgument$10(environment$1),
                                                            _2: ($unit$3) => {
                                                              return {
                                                                tag: "Run",
                                                                _1: () => {
                                                                  const effArgument$11 = Iris_Effect_Eff.fork(Iris_Effect_Eff.finally(die("finalizer"))(delay(1e3 | 0)));
                                                                  return {
                                                                    tag: "Bind",
                                                                    _1: effArgument$11(environment$1),
                                                                    _2: (killed) => {
                                                                      return {
                                                                        tag: "Run",
                                                                        _1: () => {
                                                                          const effArgument$12 = ($environment) => {
                                                                            return Iris_Effect_Fiber.killStep(killed);
                                                                          };
                                                                          return {
                                                                            tag: "Bind",
                                                                            _1: effArgument$12(environment$1),
                                                                            _2: ($unit$4) => {
                                                                              return {
                                                                                tag: "Run",
                                                                                _1: () => {
                                                                                  const effArgument$13 = Iris_Effect_Eff.await(killed);
                                                                                  return {
                                                                                    tag: "Bind",
                                                                                    _1: effArgument$13(environment$1),
                                                                                    _2: (killedExit) => {
                                                                                      return {
                                                                                        tag: "Run",
                                                                                        _1: () => {
                                                                                          const effArgument$14 = say("kill with failing finalizer: " + describe(killedExit));
                                                                                          return {
                                                                                            tag: "Bind",
                                                                                            _1: effArgument$14(environment$1),
                                                                                            _2: ($unit$5) => {
                                                                                              return {
                                                                                                tag: "Run",
                                                                                                _1: () => {
                                                                                                  const effArgument$15 = outcome(report$1, "null", (environment$5) => {
                                                                                                    return {
                                                                                                      tag: "Run",
                                                                                                      _1: () => {
                                                                                                        const value$1 = throwNull();
                                                                                                        return {
                                                                                                          tag: "Pure",
                                                                                                          _1: value$1
                                                                                                        };
                                                                                                      }
                                                                                                    };
                                                                                                  });
                                                                                                  return {
                                                                                                    tag: "Bind",
                                                                                                    _1: effArgument$15(environment$1),
                                                                                                    _2: ($unit$6) => {
                                                                                                      return {
                                                                                                        tag: "Run",
                                                                                                        _1: () => {
                                                                                                          const effArgument$16 = outcome(report$1, "hostile", (environment$6) => {
                                                                                                            return {
                                                                                                              tag: "Run",
                                                                                                              _1: () => {
                                                                                                                const value$2 = throwHostile();
                                                                                                                return {
                                                                                                                  tag: "Pure",
                                                                                                                  _1: value$2
                                                                                                                };
                                                                                                              }
                                                                                                            };
                                                                                                          });
                                                                                                          return {
                                                                                                            tag: "Bind",
                                                                                                            _1: effArgument$16(environment$1),
                                                                                                            _2: ($unit$7) => say("parent continues")(environment$1)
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
  })(report));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
export function launchDefect(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(die("root"));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
export function observeLaunchedDefect(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(die("observed"));
  return () => {
    const observedRoot = $action();
    const $action$1 = Iris_Effect_Eff.run(Iris_Effect_Eff.await(observedRoot))(ignoreExit);
    $action$1();
    return Data_Unit.unit;
  };
}
export function killWithThrowingCanceler(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(throwingCanceler);
  return () => {
    const target = $action();
    const $action$1 = Iris_Effect_Eff.run(($environment) => Iris_Effect_Fiber.killStep(target))(ignoreExit);
    $action$1();
    return Data_Unit.unit;
  };
}
export function liftEffectDefect(report) {
  const $action = Iris_Effect_Eff.run(die("action"))((composeArgument) => report(describe(composeArgument)));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
export function serviceStartupDefect(report) {
  const $action = Iris_Effect_Eff.run((environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Pure",
          _1: startupEnvironment["Main.Startup"]
        };
      }
    };
  })((composeArgument) => report(describe(composeArgument)));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
export function forkServiceStartupDefect(report) {
  const $action$2 = Iris_Effect_Eff.run((environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Fork",
          _1: Iris_Effect_Fiber.deferStep(($unit) => {
            return {
              tag: "Run",
              _1: () => {
                return {
                  tag: "Pure",
                  _1: startupEnvironment["Main.Startup"]
                };
              }
            };
          }),
          _2: Control_Category.identity(Control_Category.categoryFn)
        };
      }
    };
  })((parent) => {
    const $action = report("parent " + describe(parent));
    return () => {
      $action();
      if (parent.tag === "Succeeded") {
        const { _1: child } = parent;
        const $function = Iris_Effect_Eff.run(Iris_Effect_Eff.await(child));
        const composeOuter = (right) => {
          return "child " + right;
        };
        const composeInner = (composeArgument) => {
          return composeOuter(describeAwaited(composeArgument));
        };
        const $result = (composeArgument$1) => report(composeInner(composeArgument$1));
        const $action$1 = $function($result);
        $action$1();
        return Data_Unit.unit;
      }
      return Data_Unit.unit;
    };
  });
  return () => {
    $action$2();
    return Data_Unit.unit;
  };
}
export function finallyServiceStartupDefect(report) {
  const release = Data_Functor.map(Iris_Effect_Eff.functorEff)(($b) => Data_Unit.unit)((environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Pure",
          _1: environment["Main.Startup"]
        };
      }
    };
  });
  const effArgument = Iris_Effect_Eff.finally(release)(die("body"));
  const $result$1 = (environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        return effArgument(startupEnvironment);
      }
    };
  };
  const $result = Iris_Effect_Eff.run($result$1)((composeArgument) => report(describe(composeArgument)));
  return () => {
    $result();
    return Data_Unit.unit;
  };
}
function resumeAfterCallback(report, label, callback) {
  const $value = () => {
    return Data_Unit.unit;
  };
  return () => {
    let resumeReference = $value;
    const pending = Iris_Effect_Eff.async((resume) => {
      const $value$1 = resume({
        tag: "Right",
        _1: 42 | 0
      });
      return () => {
        resumeReference = $value$1;
        return (environment) => ({
          tag: "Pure",
          _1: Data_Unit.unit
        });
      };
    });
    const $action = Iris_Effect_Eff.run(pending)(callback);
    const fiber = $action();
    const $action$1 = Iris_Effect_Eff.run(Iris_Effect_Eff.await(fiber))((exit) => {
      let $result;
      $case: {
        if (exit.tag === "Succeeded" && exit._1.tag === "Succeeded") {
          const { _1: value } = exit._1;
          $result = label + (": awaited succeeded " + Data_Show_showIntImpl(value));
          break $case;
        }
        $result = label + (": " + describeAwaited(exit));
        break $case;
      }
      return report($result);
    });
    $action$1();
    const resume$1 = resumeReference;
    const $action$2 = Effect_Exception.try(resume$1);
    const escaped = $action$2();
    if (escaped.tag === "Left") {
      return report(label + " escaped")();
    }
    if (escaped.tag === "Right") {
      return Data_Unit.unit;
    }
    throw $runtime.patternFailure();
  };
}
export function callbackDefects(report) {
  const $action = resumeAfterCallback(report, "construct", ($exit) => Effect_Exception.throwException(Effect_Exception.error("construct"))());
  return () => {
    $action();
    return resumeAfterCallback(report, "execute", ($exit$1) => boom("execute"))();
  };
}
const boom = $foreign["boom"];
const throwNull = $foreign["throwNull"];
const throwHostile = $foreign["throwHostile"];
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
const startupEnvironment = $foreign["startupEnvironment"];
export const superviseChildDefect = (() => {
  const $action = Iris_Effect_Eff.run(Iris_Effect_Eff.supervise(Iris_Effect_Eff.fork(die("child"))))(ignoreExit);
  return () => {
    $action();
    return Data_Unit.unit;
  };
})();
const throwingCanceler = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ Iris_Effect_Eff.async(($function) => {
    const $value = die("canceler");
    return () => {
      return $value;
    };
  });
})();
