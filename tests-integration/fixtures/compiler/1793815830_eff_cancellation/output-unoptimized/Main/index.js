import * as $runtime from "../runtime.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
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
function program(report) {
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
                const effArgument$3 = say(report)("forked");
                const environment$2 = environment$1;
                return {
                  tag: "Bind",
                  _1: effArgument$3(environment$2),
                  _2: ($unit) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$4 = Iris_Effect_Eff.kill(sleeping);
                        const environment$3 = environment$2;
                        return {
                          tag: "Bind",
                          _1: effArgument$4(environment$3),
                          _2: ($unit$1) => {
                            return {
                              tag: "Run",
                              _1: () => {
                                const effArgument$5 = say(report)("killed");
                                const environment$4 = environment$3;
                                return {
                                  tag: "Bind",
                                  _1: effArgument$5(environment$4),
                                  _2: ($unit$2) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const effArgument$6 = Iris_Effect_Eff.await(sleeping);
                                        const environment$5 = environment$4;
                                        return {
                                          tag: "Bind",
                                          _1: effArgument$6(environment$5),
                                          _2: (sleepingExit) => {
                                            return {
                                              tag: "Run",
                                              _1: () => {
                                                const effArgument$7 = say(report)("sleeping " + describe(sleepingExit));
                                                const environment$6 = environment$5;
                                                return {
                                                  tag: "Bind",
                                                  _1: effArgument$7(environment$6),
                                                  _2: ($unit$3) => {
                                                    return {
                                                      tag: "Run",
                                                      _1: () => {
                                                        const effArgument$8 = Iris_Effect_Eff.fork((environment$7) => ({
                                                          tag: "Pure",
                                                          _1: Data_Unit.unit
                                                        }));
                                                        const environment$8 = environment$6;
                                                        return {
                                                          tag: "Bind",
                                                          _1: effArgument$8(environment$8),
                                                          _2: (finished) => {
                                                            return {
                                                              tag: "Run",
                                                              _1: () => {
                                                                const effArgument$9 = Iris_Effect_Eff.await(finished);
                                                                const environment$9 = environment$8;
                                                                return {
                                                                  tag: "Bind",
                                                                  _1: effArgument$9(environment$9),
                                                                  _2: ($exit) => {
                                                                    return {
                                                                      tag: "Run",
                                                                      _1: () => {
                                                                        const effArgument$10 = Iris_Effect_Eff.kill(finished);
                                                                        const environment$10 = environment$9;
                                                                        return {
                                                                          tag: "Bind",
                                                                          _1: effArgument$10(environment$10),
                                                                          _2: ($unit$4) => {
                                                                            return {
                                                                              tag: "Run",
                                                                              _1: () => {
                                                                                const effArgument$11 = Iris_Effect_Eff.await(finished);
                                                                                const environment$11 = environment$10;
                                                                                return {
                                                                                  tag: "Bind",
                                                                                  _1: effArgument$11(environment$11),
                                                                                  _2: (finishedExit) => {
                                                                                    return {
                                                                                      tag: "Run",
                                                                                      _1: () => {
                                                                                        const effArgument$12 = say(report)("finished " + describe(finishedExit));
                                                                                        const environment$12 = environment$11;
                                                                                        return {
                                                                                          tag: "Bind",
                                                                                          _1: effArgument$12(environment$12),
                                                                                          _2: ($unit$5) => {
                                                                                            return {
                                                                                              tag: "Run",
                                                                                              _1: () => {
                                                                                                const effArgument$13 = sleep(report)(20 | 0);
                                                                                                const environment$13 = environment$12;
                                                                                                return {
                                                                                                  tag: "Bind",
                                                                                                  _1: effArgument$13(environment$13),
                                                                                                  _2: ($unit$6) => say(report)("done")(environment$13)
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
  const $action = Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(program(report));
  return () => {
    $action();
    return Data_Unit.unit;
  };
}
function exitTag(section434) {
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
}
function serviceCanceler(environment) {
  return {
    tag: "Run",
    _1: () => {
      const environment$1 = environment;
      const environment$2 = environment$1;
      const cancel = environment$2["Main.Canceler"];
      const value = cancel();
      return {
        tag: "Pure",
        _1: value
      };
    }
  };
}
function runWithCanceler(report) {
  return (observe) => {
    return (program$1) => {
      const environment = Iris_Effect_Environment.singleton({})({ reflectSymbol: ($proxy) => "Main.Canceler" })({})(report("cancel"));
      return Iris_Effect_Eff.run((environment$1) => {
        return {
          tag: "Run",
          _1: () => {
            return program$1(environment);
          }
        };
      })(observe);
    };
  };
}
function recordExit(report) {
  return (composeArgument) => report(exitTag(composeArgument));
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
  const $function = Control_Bind.bind(Effect.bindEffect);
  return $function(() => {
    return resume.value;
  })(Data_Foldable.sequence_(Effect.applicativeEffect)(Data_Foldable.foldableMaybe));
}
export function runServiceCanceler(report) {
  const $action$1 = runWithCanceler(report)(recordExit(report))(Iris_Effect_Eff.async((callback) => {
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
    const $action$2 = runWithCanceler(report)(recordExit(report))(Iris_Effect_Eff.async(($function) => {
      return () => {
        return serviceCanceler;
      };
    }));
    const pending = $action$2();
    const $action$3 = report("killing");
    $action$3();
    const $action$4 = runWithCanceler(report)(recordExit(report))(Iris_Effect_Eff.kill(pending));
    $action$4();
    return Data_Unit.unit;
  };
}
export function runThrowingObserver(report) {
  const $action = runWithCanceler(report)(($exit) => Effect_Exception.throw("observer"))(Iris_Effect_Eff.async(($function) => {
    return () => {
      return serviceCanceler;
    };
  }));
  return () => {
    const target = $action();
    const $action$1 = runWithCanceler(report)(recordExit(report))(Iris_Effect_Eff.kill(target));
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
        const $action$1 = Data_Foldable.for_(Effect.applicativeEffect)(Data_Foldable.foldableMaybe)(fiber)((target) => runWithCanceler(report)(recordExit(report))(Iris_Effect_Eff.kill(target)));
        $action$1();
        const $action$2 = report("registered");
        $action$2();
        return serviceCanceler;
      };
    });
    const $function = runWithCanceler(report)(recordExit(report));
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
    const $action$3 = $function($result);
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
    const $action = runWithCanceler(report)(recordExit(report))(Iris_Effect_Eff.finally(waitForResume(resume))(Iris_Effect_Eff.async(($function) => {
      return () => {
        return serviceCanceler;
      };
    })));
    const guarded = $action();
    const $action$1 = runWithCanceler(report)(recordExit(report))(Iris_Effect_Eff.kill(guarded));
    $action$1();
    const $action$2 = runWithCanceler(report)(recordExit(report))(Iris_Effect_Eff.kill(guarded));
    $action$2();
    const $action$3 = report("resuming");
    $action$3();
    return resumeWaiting(resume)();
  };
}
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
