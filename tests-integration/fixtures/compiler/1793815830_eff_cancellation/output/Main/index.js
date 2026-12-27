import * as $runtime from "../runtime.js";
import "../Control.Bind/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import { bindE as Effect_bindE } from "../Effect/foreign.js";
import { insertKey as Iris_Effect_Environment_insertKey } from "../Iris.Effect.Environment/foreign.js";
import * as $foreign from "./foreign.js";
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
function $Right($value0) {
  return {
    tag: "Right",
    _1: $value0
  };
}
function $Run($value0) {
  return {
    tag: "Run",
    _1: $value0
  };
}
function say(report, message) {
  const effArgument = report(message);
  return (environment) => {
    return /* @__PURE__ */ $Run(() => {
      const value = effArgument();
      return /* @__PURE__ */ $Pure(value);
    });
  };
}
function sleep(report, milliseconds) {
  return Iris_Effect_Eff.async((callback) => {
    const $action = setTimeout(milliseconds)(callback(/* @__PURE__ */ $Right(Data_Unit.unit)));
    return () => {
      const identifier = $action();
      const effArgument = say(report, "canceler");
      const effArgument$1 = clearTimeout(identifier);
      return (environment) => {
        return /* @__PURE__ */ $Run(() => {
          return /* @__PURE__ */ $Bind(effArgument(environment), (firstValue) => {
            return /* @__PURE__ */ $Run(() => {
              const secondValue = effArgument$1();
              return /* @__PURE__ */ $Pure(secondValue);
            });
          });
        });
      };
    };
  });
}
function describe(section206) {
  if (section206.tag === "Succeeded") {
    return "succeeded";
  }
  if (section206.tag === "Failed") {
    const { _1: error } = section206;
    return "failed " + error;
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
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (error) => report("uncaught " + error) })(((report$1) => {
    const $function = Iris_Effect_Eff.fork;
    const effArgument$1 = sleep(report$1, 1e3 | 0);
    const effArgument$2 = say(report$1, "woke");
    const $result = (environment) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument$1(environment), (firstValue) => /* @__PURE__ */ $Bind(effArgument$2(environment), (secondValue) => /* @__PURE__ */ $Pure(secondValue)));
      });
    };
    const effArgument = $function($result);
    return (environment$1) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment$1), (sleeping) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$3 = say(report$1, "forked");
            return /* @__PURE__ */ $Bind(effArgument$3(environment$1), ($unit) => {
              return /* @__PURE__ */ $Run(() => {
                const effArgument$4 = Iris_Effect_Eff.kill(sleeping);
                return /* @__PURE__ */ $Bind(effArgument$4(environment$1), ($unit$1) => {
                  return /* @__PURE__ */ $Run(() => {
                    const effArgument$5 = say(report$1, "killed");
                    return /* @__PURE__ */ $Bind(effArgument$5(environment$1), ($unit$2) => {
                      return /* @__PURE__ */ $Run(() => {
                        const effArgument$6 = Iris_Effect_Eff.await(sleeping);
                        return /* @__PURE__ */ $Bind(effArgument$6(environment$1), (sleepingExit) => {
                          return /* @__PURE__ */ $Run(() => {
                            const effArgument$7 = say(report$1, "sleeping " + describe(sleepingExit));
                            return /* @__PURE__ */ $Bind(effArgument$7(environment$1), ($unit$3) => {
                              return /* @__PURE__ */ $Run(() => {
                                const effArgument$8 = Iris_Effect_Eff.fork((environment$2) => /* @__PURE__ */ $Pure(Data_Unit.unit));
                                return /* @__PURE__ */ $Bind(effArgument$8(environment$1), (finished) => {
                                  return /* @__PURE__ */ $Run(() => {
                                    const effArgument$9 = Iris_Effect_Eff.await(finished);
                                    return /* @__PURE__ */ $Bind(effArgument$9(environment$1), ($exit) => {
                                      return /* @__PURE__ */ $Run(() => {
                                        const effArgument$10 = Iris_Effect_Eff.kill(finished);
                                        return /* @__PURE__ */ $Bind(effArgument$10(environment$1), ($unit$4) => {
                                          return /* @__PURE__ */ $Run(() => {
                                            const effArgument$11 = Iris_Effect_Eff.await(finished);
                                            return /* @__PURE__ */ $Bind(effArgument$11(environment$1), (finishedExit) => {
                                              return /* @__PURE__ */ $Run(() => {
                                                const effArgument$12 = say(report$1, "finished " + describe(finishedExit));
                                                return /* @__PURE__ */ $Bind(effArgument$12(environment$1), ($unit$5) => {
                                                  return /* @__PURE__ */ $Run(() => {
                                                    const effArgument$13 = sleep(report$1, 20 | 0);
                                                    return /* @__PURE__ */ $Bind(effArgument$13(environment$1), ($unit$6) => say(report$1, "done")(environment$1));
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
function serviceCanceler(environment) {
  return /* @__PURE__ */ $Run(() => {
    const cancel = environment["Main.Canceler"];
    const value = cancel();
    return /* @__PURE__ */ $Pure(value);
  });
}
function runWithCanceler(report, observe, program) {
  const service = report("cancel");
  const environment = Iris_Effect_Environment_insertKey("Main.Canceler")(service)(Iris_Effect_Environment.none);
  return Iris_Effect_Eff.run((environment$1) => {
    return /* @__PURE__ */ $Run(() => {
      return program(environment);
    });
  })(observe);
}
function recordExit(report) {
  return (composeArgument) => {
    return /* @__PURE__ */ report(/* @__PURE__ */ ((section434) => {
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
      _1: callback(/* @__PURE__ */ $Right(Data_Unit.unit))
    };
    return () => {
      resume.value = $value;
      return serviceCanceler;
    };
  });
}
function resumeWaiting(resume) {
  return /* @__PURE__ */ Effect_bindE(() => {
    return resume.value;
  })(/* @__PURE__ */ Data_Foldable.sequence_(Effect.applicativeEffect)(Data_Foldable.foldableMaybe));
}
export function runServiceCanceler(report) {
  const $action$1 = runWithCanceler(report, recordExit(report), Iris_Effect_Eff.async((callback) => {
    const $action = callback(/* @__PURE__ */ $Right(42 | 0));
    return () => {
      const $unit = $action();
      return serviceCanceler;
    };
  }));
  return () => {
    const $fiber = $action$1();
    const $action$2 = runWithCanceler(report, recordExit(report), Iris_Effect_Eff.async(($function) => {
      return () => {
        return serviceCanceler;
      };
    }));
    const pending = $action$2();
    const $action$3 = report("killing");
    const $unit$1 = $action$3();
    return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(runWithCanceler(report, recordExit(report), Iris_Effect_Eff.kill(pending))))();
  };
}
export function runThrowingObserver(report) {
  const $action = runWithCanceler(report, ($exit) => Effect_Exception.throw("observer"), Iris_Effect_Eff.async(($function) => {
    return () => {
      return serviceCanceler;
    };
  }));
  return () => {
    const target = $action();
    return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(runWithCanceler(report, recordExit(report), Iris_Effect_Eff.kill(target))))();
  };
}
export function runSelfKill(report) {
  return () => {
    const resume = { value: "Nothing" };
    let self = "Nothing";
    const killSelf = Iris_Effect_Eff.async((callback) => {
      const $action = callback(/* @__PURE__ */ $Right(Data_Unit.unit));
      return () => {
        const $unit = $action();
        const fiber = self;
        const $action$1 = /* @__PURE__ */ Data_Foldable.for_(Effect.applicativeEffect)(Data_Foldable.foldableMaybe)(fiber)((target) => runWithCanceler(report, recordExit(report), Iris_Effect_Eff.kill(target)));
        const $unit$1 = $action$1();
        const $action$2 = report("registered");
        const $unit$2 = $action$2();
        return serviceCanceler;
      };
    });
    const $argument = recordExit(report);
    const effArgument = waitForResume(resume);
    const $result = (environment) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment), (firstValue) => /* @__PURE__ */ $Bind(killSelf(environment), (secondValue) => /* @__PURE__ */ $Pure(secondValue)));
      });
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
    const $action$1 = /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(runWithCanceler(report, recordExit(report), Iris_Effect_Eff.kill(guarded)));
    const $unit = $action$1();
    const $action$2 = /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(runWithCanceler(report, recordExit(report), Iris_Effect_Eff.kill(guarded)));
    const $unit$1 = $action$2();
    const $action$3 = report("resuming");
    const $unit$2 = $action$3();
    return resumeWaiting(resume)();
  };
}
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
