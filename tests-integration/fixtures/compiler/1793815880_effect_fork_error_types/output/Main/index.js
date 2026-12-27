import * as Data_Functor from "../Data.Functor/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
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
function $Catch($value0, $value1) {
  return {
    tag: "Catch",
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
function $Throw($value0) {
  return {
    tag: "Throw",
    _1: $value0
  };
}
function delay(milliseconds) {
  return Iris_Effect_Eff.async((callback) => {
    const $action = setTimeout(milliseconds)(callback(/* @__PURE__ */ $Right(Data_Unit.unit)));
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
function describe(section137) {
  if (section137.tag === "Left") {
    const { _1: error } = section137;
    return "failed " + error;
  }
  if (section137.tag === "Right") {
    const { _1: value } = section137;
    return "succeeded " + /* @__PURE__ */ Data_Show_showIntImpl(value);
  }
  throw $runtime.patternFailure();
}
function describeExit(section179) {
  if (section179 === "Cancelled") {
    return "cancelled";
  }
  if (section179.tag === "Failed") {
    return "failed";
  }
  if (section179.tag === "Succeeded") {
    return "succeeded";
  }
  if (section179.tag === "Died") {
    return "died";
  }
  throw $runtime.patternFailure();
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.launch({ onUncaught: (code) => report("uncaught " + /* @__PURE__ */ Data_Show_showIntImpl(code)) })(((report$1) => {
    const effArgument = Iris_Effect_Eff.fork((environment) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Catch(innerRelease(environment), (caughtError) => /* @__PURE__ */ $Throw(1 | 0));
      });
    });
    return (environment$1) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment$1), (mapped) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$1 = Iris_Effect_Eff.fork((environment$2) => {
              return /* @__PURE__ */ $Run(() => {
                return /* @__PURE__ */ $Catch(innerCanceler(environment$2), (caughtError$1) => /* @__PURE__ */ $Throw(2 | 0));
              });
            });
            return /* @__PURE__ */ $Bind(effArgument$1(environment$1), (cancelled) => {
              return /* @__PURE__ */ $Run(() => {
                const effArgument$2 = delay(20 | 0);
                return /* @__PURE__ */ $Bind(effArgument$2(environment$1), ($unit) => {
                  return /* @__PURE__ */ $Run(() => {
                    const effArgument$3 = Iris_Effect_Eff.kill(mapped);
                    return /* @__PURE__ */ $Bind(effArgument$3(environment$1), ($unit$1) => {
                      return /* @__PURE__ */ $Run(() => {
                        const effArgument$4 = Iris_Effect_Eff.kill(cancelled);
                        return /* @__PURE__ */ $Bind(effArgument$4(environment$1), ($unit$2) => {
                          return /* @__PURE__ */ $Run(() => {
                            const effArgument$5 = Iris_Effect_Eff.await(mapped);
                            return /* @__PURE__ */ $Bind(effArgument$5(environment$1), (joinedMapped) => {
                              return /* @__PURE__ */ $Run(() => {
                                const effArgument$6 = Iris_Effect_Eff.await(cancelled);
                                return /* @__PURE__ */ $Bind(effArgument$6(environment$1), (joinedCancelled) => {
                                  return /* @__PURE__ */ $Run(() => {
                                    const effArgument$7 = report$1(describeExit(joinedMapped) + (", " + describeExit(joinedCancelled)));
                                    const $unit$3 = effArgument$7();
                                    const effArgument$8 = ((report$2) => {
                                      const effArgument$9 = Iris_Effect_Eff.fork((environment$3) => /* @__PURE__ */ $Throw("detached child failure"));
                                      return (environment$4) => {
                                        return /* @__PURE__ */ $Run(() => {
                                          return /* @__PURE__ */ $Bind(effArgument$9(environment$4), ($fiber) => {
                                            return /* @__PURE__ */ $Run(() => {
                                              const $function = Iris_Effect_Eff.fork;
                                              const effArgument$11 = delay(10 | 0);
                                              const $result = (environment$5) => {
                                                return /* @__PURE__ */ $Run(() => {
                                                  return /* @__PURE__ */ $Bind(effArgument$11(environment$5), (firstValue) => /* @__PURE__ */ $Throw("joined child failure"));
                                                });
                                              };
                                              const effArgument$10 = $function($result);
                                              return /* @__PURE__ */ $Bind(effArgument$10(environment$4), (failing) => {
                                                return /* @__PURE__ */ $Run(() => {
                                                  const $function$1 = Iris_Effect_Eff.fork;
                                                  const effArgument$13 = delay(10 | 0);
                                                  const $result$1 = (environment$6) => {
                                                    return /* @__PURE__ */ $Run(() => {
                                                      return /* @__PURE__ */ $Bind(effArgument$13(environment$6), (firstValue$1) => {
                                                        return /* @__PURE__ */ $Run(() => {
                                                          return /* @__PURE__ */ $Pure(5 | 0);
                                                        });
                                                      });
                                                    });
                                                  };
                                                  const effArgument$12 = $function$1($result$1);
                                                  return /* @__PURE__ */ $Bind(effArgument$12(environment$4), (succeeding) => {
                                                    return /* @__PURE__ */ $Run(() => {
                                                      const effArgument$14 = Iris_Effect_Eff.fork(innerRelease);
                                                      return /* @__PURE__ */ $Bind(effArgument$14(environment$4), (guarded) => {
                                                        return /* @__PURE__ */ $Run(() => {
                                                          const effArgument$15 = delay(20 | 0);
                                                          return /* @__PURE__ */ $Bind(effArgument$15(environment$4), ($unit$4) => {
                                                            return /* @__PURE__ */ $Run(() => {
                                                              const effArgument$16 = Iris_Effect_Eff.kill(guarded);
                                                              return /* @__PURE__ */ $Bind(effArgument$16(environment$4), ($unit$5) => {
                                                                return /* @__PURE__ */ $Run(() => {
                                                                  const effArgument$17 = Iris_Effect_Eff.join(failing);
                                                                  return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(/* @__PURE__ */ $Bind(effArgument$17(environment$4), (attemptValue) => /* @__PURE__ */ $Pure(/* @__PURE__ */ $Right(attemptValue))), (caughtError$2) => /* @__PURE__ */ $Pure({
                                                                    tag: "Left",
                                                                    _1: caughtError$2
                                                                  })), (joinedFailing) => {
                                                                    return /* @__PURE__ */ $Run(() => {
                                                                      const effArgument$18 = Iris_Effect_Eff.join(succeeding);
                                                                      return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(/* @__PURE__ */ $Bind(effArgument$18(environment$4), (attemptValue$1) => /* @__PURE__ */ $Pure(/* @__PURE__ */ $Right(attemptValue$1))), (caughtError$3) => /* @__PURE__ */ $Pure({
                                                                        tag: "Left",
                                                                        _1: caughtError$3
                                                                      })), (joinedSucceeding) => {
                                                                        return /* @__PURE__ */ $Run(() => {
                                                                          const $function$2 = Iris_Effect_Eff.fork;
                                                                          const effArgument$20 = Iris_Effect_Eff.join(guarded);
                                                                          const $result$2 = (environment$7) => {
                                                                            return /* @__PURE__ */ $Run(() => {
                                                                              return /* @__PURE__ */ $Catch(/* @__PURE__ */ $Bind(effArgument$20(environment$7), (attemptValue$2) => /* @__PURE__ */ $Pure(/* @__PURE__ */ $Right(attemptValue$2))), (caughtError$4) => /* @__PURE__ */ $Pure({
                                                                                tag: "Left",
                                                                                _1: caughtError$4
                                                                              }));
                                                                            });
                                                                          };
                                                                          const effArgument$19 = $function$2($result$2);
                                                                          return /* @__PURE__ */ $Bind(effArgument$19(environment$4), (joining) => {
                                                                            return /* @__PURE__ */ $Run(() => {
                                                                              const effArgument$21 = Iris_Effect_Eff.await(joining);
                                                                              return /* @__PURE__ */ $Bind(effArgument$21(environment$4), (joinedGuarded) => {
                                                                                return /* @__PURE__ */ $Run(() => {
                                                                                  const effArgument$22 = report$2(describe(joinedFailing) + (", " + (describe(joinedSucceeding) + (", " + describeExit(joinedGuarded)))));
                                                                                  const $unit$6 = effArgument$22();
                                                                                  return /* @__PURE__ */ $Throw("parent failure");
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
                                    })(report$1);
                                    return /* @__PURE__ */ $Bind(/* @__PURE__ */ $Catch(effArgument$8(environment$1), (caughtError$5) => {
                                      return /* @__PURE__ */ $Run(() => {
                                        const effArgument$23 = report$1("caught " + caughtError$5);
                                        const $unit$7 = effArgument$23();
                                        return /* @__PURE__ */ $Throw(99 | 0);
                                      });
                                    }), ($int) => /* @__PURE__ */ $Pure(Data_Unit.unit));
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
const setTimeout = $foreign["setTimeout"];
const clearTimeout = $foreign["clearTimeout"];
const innerRelease = /* @__PURE__ */ (() => {
  return Iris_Effect_Eff.bracket((environment) => /* @__PURE__ */ $Pure(Data_Unit.unit))(($unit) => (environment$1) => /* @__PURE__ */ $Throw("release"))(($unit$1) => {
    const effArgument = delay(1e3 | 0);
    return (environment$2) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment$2), (firstValue) => {
          return /* @__PURE__ */ $Run(() => {
            return /* @__PURE__ */ $Pure(9 | 0);
          });
        });
      });
    };
  });
})();
const innerCanceler = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ Iris_Effect_Eff.async(($function) => {
    const $value = (environment) => /* @__PURE__ */ $Throw("cleanup");
    return () => {
      return $value;
    };
  });
})();
