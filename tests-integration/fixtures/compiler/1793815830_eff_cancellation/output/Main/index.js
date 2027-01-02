import * as $runtime from "../runtime.js";
import "../Control.Bind/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
import { bindE as Effect_bindE } from "../Effect/foreign.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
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
function sleep(report, milliseconds) {
  return Iris_Effect_Eff.async((callback) => {
    const $action = setTimeout(milliseconds)(callback({
      tag: "Right",
      _1: Data_Unit.unit
    }));
    return () => {
      const identifier = $action();
      const effArgument = say(report, "canceler");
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
function describe(section206) {
  if (section206.tag === "Succeeded") {
    return "succeeded";
  }
  if (section206.tag === "Failed") {
    return "failed " + section206._1;
  }
  if (section206 === "Cancelled") {
    return "cancelled";
  }
  if (section206.tag === "Died") {
    return "died";
  }
  throw $runtime.patternFailure();
}
export function run(report) {
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
    const effArgument$1 = sleep(report$1, 1e3 | 0);
    const effArgument$2 = say(report$1, "woke");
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
    const effArgument = Iris_Effect_Eff.fork($result);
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
                  const effArgument$3 = say(report$1, "forked");
                  return {
                    tag: "Bind",
                    _1: effArgument$3(environment$1),
                    _2: ($unit) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$4 = ($environment) => {
                            return Iris_Effect_Fiber.killStep(sleeping);
                          };
                          return {
                            tag: "Bind",
                            _1: effArgument$4(environment$1),
                            _2: ($unit$1) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const effArgument$5 = say(report$1, "killed");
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
                                                  const effArgument$7 = say(report$1, "sleeping " + describe(sleepingExit));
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
                                                                          const effArgument$10 = ($environment$1) => {
                                                                            return Iris_Effect_Fiber.killStep(finished);
                                                                          };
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
                                                                                          const effArgument$12 = say(report$1, "finished " + describe(finishedExit));
                                                                                          return {
                                                                                            tag: "Bind",
                                                                                            _1: effArgument$12(environment$1),
                                                                                            _2: ($unit$5) => {
                                                                                              return {
                                                                                                tag: "Run",
                                                                                                _1: () => {
                                                                                                  const effArgument$13 = sleep(report$1, 20 | 0);
                                                                                                  return {
                                                                                                    tag: "Bind",
                                                                                                    _1: effArgument$13(environment$1),
                                                                                                    _2: ($unit$6) => say(report$1, "done")(environment$1)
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
function serviceCanceler(environment) {
  return {
    tag: "Run",
    _1: () => {
      const cancel = environment["Main.Canceler"];
      const value = cancel();
      return {
        tag: "Pure",
        _1: value
      };
    }
  };
}
function runWithCanceler(report, observe, program) {
  const service = report("cancel");
  const environment = Iris_Effect_Environment_insertKey("Main.Canceler")(service)(Iris_Effect_Environment.none);
  return Iris_Effect_Eff.run((environment$1) => {
    return {
      tag: "Run",
      _1: () => {
        return program(environment);
      }
    };
  })(observe);
}
function recordExit(report) {
  return (composeArgument) => {
    return report(((section434) => {
      if (section434.tag === "Succeeded") {
        return "Succeeded";
      }
      if (section434.tag === "Failed") {
        return "Failed";
      }
      if (section434 === "Cancelled") {
        return "Cancelled";
      }
      if (section434.tag === "Died") {
        return "Died";
      }
      throw $runtime.patternFailure();
    })(composeArgument));
  };
}
function waitForResume(resume) {
  return Iris_Effect_Eff.async((callback) => {
    const $value = {
      tag: "Just",
      _1: callback({
        tag: "Right",
        _1: Data_Unit.unit
      })
    };
    return () => {
      resume.value = $value;
      return serviceCanceler;
    };
  });
}
function resumeWaiting(resume) {
  return Effect_bindE(() => {
    return resume.value;
  })(Data_Foldable.sequence_(Effect.applicativeEffect)(Data_Foldable.foldableMaybe));
}
export function runServiceCanceler(report) {
  const $action$1 = runWithCanceler(report, recordExit(report), Iris_Effect_Eff.async((callback) => {
    const $action = callback({
      tag: "Right",
      _1: 42 | 0
    });
    return () => {
      $action();
      return serviceCanceler;
    };
  }));
  return () => {
    $action$1();
    const $action$2 = runWithCanceler(report, recordExit(report), Iris_Effect_Eff.async(($function) => {
      return () => {
        return serviceCanceler;
      };
    }));
    const pending = $action$2();
    const $action$3 = report("killing");
    $action$3();
    const $action$4 = runWithCanceler(report, recordExit(report), ($environment) => Iris_Effect_Fiber.killStep(pending));
    $action$4();
    return Data_Unit.unit;
  };
}
export function runThrowingObserver(report) {
  const $action = runWithCanceler(report, ($exit) => Effect_Exception.throwException(Effect_Exception.error("observer")), Iris_Effect_Eff.async(($function) => {
    return () => {
      return serviceCanceler;
    };
  }));
  return () => {
    const target = $action();
    const $action$1 = runWithCanceler(report, recordExit(report), ($environment) => Iris_Effect_Fiber.killStep(target));
    $action$1();
    return Data_Unit.unit;
  };
}
export function runSelfKill(report) {
  return () => {
    const resume = { value: "Nothing" };
    let self = "Nothing";
    const killSelf = Iris_Effect_Eff.async((callback) => {
      const $action = callback({
        tag: "Right",
        _1: Data_Unit.unit
      });
      return () => {
        $action();
        const fiber = self;
        const $action$1 = Data_Foldable.for_(Effect.applicativeEffect)(Data_Foldable.foldableMaybe)(fiber)((target) => runWithCanceler(report, recordExit(report), ($environment) => Iris_Effect_Fiber.killStep(target)));
        $action$1();
        const $action$2 = report("registered");
        $action$2();
        return serviceCanceler;
      };
    });
    const $argument = recordExit(report);
    const effArgument = waitForResume(resume);
    const $result = (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: (firstValue) => ({
              tag: "Bind",
              _1: killSelf(environment),
              _2: (secondValue) => ({
                tag: "Pure",
                _1: secondValue
              })
            })
          };
        }
      };
    };
    const $action$3 = runWithCanceler(report, $argument, $result);
    const fiber$1 = $action$3();
    const $value = {
      tag: "Just",
      _1: fiber$1
    };
    self = $value;
    return resumeWaiting(resume)();
  };
}
export function runFinallyDoubleKill(report) {
  return () => {
    const resume = { value: "Nothing" };
    const $action = runWithCanceler(report, recordExit(report), Iris_Effect_Eff.finally(waitForResume(resume))(Iris_Effect_Eff.async(($function) => {
      return () => {
        return serviceCanceler;
      };
    })));
    const guarded = $action();
    const $action$1 = runWithCanceler(report, recordExit(report), ($environment) => Iris_Effect_Fiber.killStep(guarded));
    $action$1();
    const $action$2 = runWithCanceler(report, recordExit(report), ($environment$1) => Iris_Effect_Fiber.killStep(guarded));
    $action$2();
    const $action$3 = report("resuming");
    $action$3();
    return resumeWaiting(resume)();
  };
}
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
