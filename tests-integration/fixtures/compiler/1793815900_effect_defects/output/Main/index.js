import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Effect_Exception_Unsafe from "../Effect.Exception.Unsafe/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $foreign from "./foreign.js";
import * as $runtime from "../runtime.js";
function $Bind($value0, $value1) {
  return {
    tag: "Bind",
    _1: $value0,
    _2: $value1
  };
}
function $Pure($value0) {
  return {
    tag: "Pure",
    _1: $value0
  };
}
function $Run($value0) {
  return {
    tag: "Run",
    _1: $value0
  };
}
function $record($value0) {
  return { onUncaught: $value0 };
}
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
        return /* @__PURE__ */ $Run(() => {
          const value = effArgument();
          return /* @__PURE__ */ $Pure(value);
        });
      };
    };
  });
}
function die(defect) {
  const effArgument = boom(defect);
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      const value = effArgument();
      return /* @__PURE__ */ $Pure(value);
    });
  };
}
function describe(section200) {
  if (section200.tag === "Succeeded") {
    return "succeeded";
  }
  if (section200.tag === "Failed") {
    const { _1: error } = section200;
    return "failed " + error;
  }
  if (section200 === "Cancelled") {
    return "cancelled";
  }
  if (section200.tag === "Died") {
    const { _1: defect } = section200;
    return "died " + Effect_Exception.message(defect);
  }
  throw $runtime.patternFailure();
}
function describeAwaited(section258) {
  if (section258.tag === "Succeeded") {
    const { _1: exit } = section258;
    return "awaited " + describe(exit);
  }
  const exit$1 = section258;
  return describe(exit$1);
}
function ignoreExit($exit) {
  const $value = Data_Unit.unit;
  return () => {
    return $value;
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
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Bind(effArgument(environment), (fiber) => {
        return /* @__PURE__ */ $Run(() => {
          const effArgument$1 = Iris_Effect_Eff.await(fiber);
          return /* @__PURE__ */ $Bind(effArgument$1(environment), (exit) => {
            return /* @__PURE__ */ $Run(() => {
              const effArgument$2 = report(label + (": " + describe(exit)));
              const value = effArgument$2();
              return /* @__PURE__ */ $Pure(value);
            });
          });
        });
      });
    });
  };
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch(/* @__PURE__ */ $record(reportUncaught(report)))(((report$1) => {
    const say = (text) => {
      const effArgument = report$1(text);
      return (environment) => {
        return /* @__PURE__ */ $Run(() => {
          const value = effArgument();
          return /* @__PURE__ */ $Pure(value);
        });
      };
    };
    const effArgument$1 = Iris_Effect_Eff.fork(Iris_Effect_Eff.finally(say("released"))(die("boom")));
    return (environment$1) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument$1(environment$1), (dying) => {
          return /* @__PURE__ */ $Run(() => {
            const $function = Iris_Effect_Eff.fork;
            const effArgument$3 = delay(10 | 0);
            const effArgument$4 = say("sibling completed");
            const $result = (environment$2) => {
              return /* @__PURE__ */ $Run(() => {
                return /* @__PURE__ */ $Bind(effArgument$3(environment$2), (firstValue) => /* @__PURE__ */ $Bind(effArgument$4(environment$2), (secondValue) => /* @__PURE__ */ $Pure(secondValue)));
              });
            };
            const effArgument$2 = $function($result);
            return /* @__PURE__ */ $Bind(effArgument$2(environment$1), (other) => {
              return /* @__PURE__ */ $Run(() => {
                const effArgument$5 = outcome(report$1, "await", Iris_Effect_Eff.join(dying));
                return /* @__PURE__ */ $Bind(effArgument$5(environment$1), ($unit) => {
                  return /* @__PURE__ */ $Run(() => {
                    const effArgument$6 = Iris_Effect_Eff.await(other);
                    return /* @__PURE__ */ $Bind(effArgument$6(environment$1), ($exit) => {
                      return /* @__PURE__ */ $Run(() => {
                        const effArgument$8 = Iris_Effect_Eff.join(dying);
                        const $result$1 = (environment$3) => {
                          return /* @__PURE__ */ $Run(() => {
                            return {
                              tag: "Catch",
                              _1: /* @__PURE__ */ $Bind(effArgument$8(environment$3), (attemptValue) => /* @__PURE__ */ $Pure({
                                tag: "Right",
                                _1: attemptValue
                              })),
                              _2: (caughtError) => /* @__PURE__ */ $Pure({
                                tag: "Left",
                                _1: caughtError
                              })
                            };
                          });
                        };
                        const effArgument$7 = outcome(report$1, "attempt", $result$1);
                        return /* @__PURE__ */ $Bind(effArgument$7(environment$1), ($unit$1) => {
                          return /* @__PURE__ */ $Run(() => {
                            const effArgument$9 = outcome(report$1, "cleanup over typed", Iris_Effect_Eff.finally(die("cleanup"))((environment$4) => ({
                              tag: "Throw",
                              _1: "typed"
                            })));
                            return /* @__PURE__ */ $Bind(effArgument$9(environment$1), ($unit$2) => {
                              return /* @__PURE__ */ $Run(() => {
                                const effArgument$10 = outcome(report$1, "body over cleanup", Iris_Effect_Eff.finally(die("cleanup"))(die("body")));
                                return /* @__PURE__ */ $Bind(effArgument$10(environment$1), ($unit$3) => {
                                  return /* @__PURE__ */ $Run(() => {
                                    const effArgument$11 = Iris_Effect_Eff.fork(Iris_Effect_Eff.finally(die("finalizer"))(delay(1e3 | 0)));
                                    return /* @__PURE__ */ $Bind(effArgument$11(environment$1), (killed) => {
                                      return /* @__PURE__ */ $Run(() => {
                                        const effArgument$12 = Iris_Effect_Eff.kill(killed);
                                        return /* @__PURE__ */ $Bind(effArgument$12(environment$1), ($unit$4) => {
                                          return /* @__PURE__ */ $Run(() => {
                                            const effArgument$13 = Iris_Effect_Eff.await(killed);
                                            return /* @__PURE__ */ $Bind(effArgument$13(environment$1), (killedExit) => {
                                              return /* @__PURE__ */ $Run(() => {
                                                const effArgument$14 = say("kill with failing finalizer: " + describe(killedExit));
                                                return /* @__PURE__ */ $Bind(effArgument$14(environment$1), ($unit$5) => {
                                                  return /* @__PURE__ */ $Run(() => {
                                                    const effArgument$15 = outcome(report$1, "null", (environment$5) => {
                                                      return /* @__PURE__ */ $Run(() => {
                                                        const value$1 = throwNull();
                                                        return /* @__PURE__ */ $Pure(value$1);
                                                      });
                                                    });
                                                    return /* @__PURE__ */ $Bind(effArgument$15(environment$1), ($unit$6) => {
                                                      return /* @__PURE__ */ $Run(() => {
                                                        const effArgument$16 = outcome(report$1, "hostile", (environment$6) => {
                                                          return /* @__PURE__ */ $Run(() => {
                                                            const value$2 = throwHostile();
                                                            return /* @__PURE__ */ $Pure(value$2);
                                                          });
                                                        });
                                                        return /* @__PURE__ */ $Bind(effArgument$16(environment$1), ($unit$7) => say("parent continues")(environment$1));
                                                      });
                                                    });
                                                  });
                                                });
                                              });
                                            });
                                          });
                                        });
                                      });
                                    });
                                  });
                                });
                              });
                            });
                          });
                        });
                      });
                    });
                  });
                });
              });
            });
          });
        });
      });
    };
  })(report)));
}
export function launchDefect(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch(/* @__PURE__ */ $record(reportUncaught(report)))(die("root")));
}
export function observeLaunchedDefect(report) {
  const $action = Iris_Effect_Eff.launch(/* @__PURE__ */ $record(reportUncaught(report)))(die("observed"));
  return () => {
    const observedRoot = $action();
    return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(Iris_Effect_Eff.await(observedRoot))(ignoreExit)))();
  };
}
export function killWithThrowingCanceler(report) {
  const $action = Iris_Effect_Eff.launch(/* @__PURE__ */ $record(reportUncaught(report)))(throwingCanceler);
  return () => {
    const target = $action();
    return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(Iris_Effect_Eff.kill(target))(ignoreExit)))();
  };
}
export function liftEffectDefect(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(die("action"))((composeArgument) => /* @__PURE__ */ report(/* @__PURE__ */ describe(composeArgument))));
}
export function serviceStartupDefect(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run((environment) => {
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Pure(startupEnvironment["Main.Startup"]);
    });
  })((composeArgument) => /* @__PURE__ */ report(/* @__PURE__ */ describe(composeArgument))));
}
export function forkServiceStartupDefect(report) {
  const $function = Data_Functor.void(Effect.functorEffect);
  const $function$1 = Iris_Effect_Eff.run;
  const effArgument = Iris_Effect_Eff.fork((environment) => {
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Pure(environment["Main.Startup"]);
    });
  });
  const $result = (environment$1) => {
    return /* @__PURE__ */ $Run(() => {
      return effArgument(startupEnvironment);
    });
  };
  return /* @__PURE__ */ $function($function$1($result)((parent) => {
    const $action = report("parent " + describe(parent));
    return () => {
      const $unit = $action();
      if (parent.tag === "Succeeded") {
        const { _1: child } = parent;
        const $function$2 = Data_Functor.void(Effect.functorEffect);
        const $function$3 = Iris_Effect_Eff.run(Iris_Effect_Eff.await(child));
        const composeOuter = /* @__PURE__ */ Data_Semigroup.append(Data_Semigroup.semigroupString)("child ");
        const composeInner = (composeArgument) => {
          return /* @__PURE__ */ composeOuter(/* @__PURE__ */ describeAwaited(composeArgument));
        };
        const $result$1 = (composeArgument$1) => /* @__PURE__ */ report(/* @__PURE__ */ composeInner(composeArgument$1));
        return (/* @__PURE__ */ $function$2($function$3($result$1)))();
      }
      return Data_Unit.unit;
    };
  }));
}
export function finallyServiceStartupDefect(report) {
  const $function = Data_Functor.void(Effect.functorEffect);
  const release = /* @__PURE__ */ Data_Functor.void(Iris_Effect_Eff.functorEff)((environment) => {
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Pure(environment["Main.Startup"]);
    });
  });
  const $function$1 = Iris_Effect_Eff.run;
  const effArgument = Iris_Effect_Eff.finally(release)(die("body"));
  const $result$1 = (environment$1) => {
    return /* @__PURE__ */ $Run(() => {
      return effArgument(startupEnvironment);
    });
  };
  const $result = $function$1($result$1)((composeArgument) => /* @__PURE__ */ report(/* @__PURE__ */ describe(composeArgument)));
  return /* @__PURE__ */ $function($result);
}
function resumeAfterCallback(report, label, callback) {
  const $value = Data_Unit.unit;
  const $value$1 = () => {
    return $value;
  };
  return () => {
    let resumeReference = $value$1;
    const pending = Iris_Effect_Eff.async((resume) => {
      const $value$2 = resume({
        tag: "Right",
        _1: 42 | 0
      });
      return () => {
        resumeReference = $value$2;
        return (environment) => /* @__PURE__ */ $Pure(Data_Unit.unit);
      };
    });
    const $action = Iris_Effect_Eff.run(pending)(callback);
    const fiber = $action();
    const $action$1 = Iris_Effect_Eff.run(Iris_Effect_Eff.await(fiber))((exit) => {
      let $result;
      $case: {
        if (exit.tag === "Succeeded" && exit._1.tag === "Succeeded") {
          const { _1: value } = exit._1;
          $result = label + (": awaited succeeded " + /* @__PURE__ */ Data_Show_showIntImpl(value));
          break $case;
        }
        $result = label + (": " + describeAwaited(exit));
        break $case;
      }
      return report($result);
    });
    const $fiber = $action$1();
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
  const $action = resumeAfterCallback(report, "construct", ($exit) => Effect_Exception_Unsafe.unsafeThrow("construct"));
  return () => {
    const $unit = $action();
    return resumeAfterCallback(report, "execute", ($exit$1) => boom("execute"))();
  };
}
const boom = $foreign["boom"];
const throwNull = $foreign["throwNull"];
const throwHostile = $foreign["throwHostile"];
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
const startupEnvironment = $foreign["startupEnvironment"];
export const superviseChildDefect = /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(Iris_Effect_Eff.supervise(Iris_Effect_Eff.fork(die("child"))))(ignoreExit));
const throwingCanceler = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ Iris_Effect_Eff.async(($function) => {
    const $value = die("canceler");
    return () => {
      return $value;
    };
  });
})();
