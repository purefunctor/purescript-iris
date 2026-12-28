import * as $runtime from "../runtime.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function describe(section72) {
  if (section72.tag === "Died") {
    const { _1: defect } = section72;
    return Effect_Exception.message(defect);
  }
  if (section72 === "Cancelled") {
    return "cancelled";
  }
  if (section72.tag === "Succeeded") {
    return "done";
  }
  if (section72.tag === "Failed") {
    const { _1: error } = section72;
    return error;
  }
  throw $runtime.patternFailure();
}
function interrupt(wait) {
  return (another) => {
    return (report) => {
      const $action = Iris_Effect_Eff.run((environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: Iris_Effect_Deferred.new(environment),
              _2: (gate) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const $function = Iris_Effect_Eff.fork;
                    const effArgument$1 = Iris_Effect_Deferred.await(gate);
                    const $result = (environment$1) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          return {
                            tag: "Bind",
                            _1: effArgument$1(environment$1),
                            _2: ($unit) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const effArgument$2 = /* @__PURE__ */ Control_Apply.applySecond(Effect.applyEffect)(report("throw"))(Effect_Exception.throw("boom"));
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
                    };
                    const effArgument = $function($result);
                    return {
                      tag: "Bind",
                      _1: effArgument(environment),
                      _2: (child) => {
                        return {
                          tag: "Run",
                          _1: () => {
                            const effArgument$3 = Iris_Effect_Eff.fork(wait(child));
                            return {
                              tag: "Bind",
                              _1: effArgument$3(environment),
                              _2: (waiter) => {
                                return {
                                  tag: "Run",
                                  _1: () => {
                                    const $function$1 = Data_Functor.void(Iris_Effect_Eff.functorEff);
                                    const $function$2 = Iris_Effect_Eff.fork;
                                    const effArgument$5 = Iris_Effect_Eff.await(child);
                                    const $result$1 = (environment$2) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          return {
                                            tag: "Bind",
                                            _1: effArgument$5(environment$2),
                                            _2: (composeArgument) => {
                                              return {
                                                tag: "Run",
                                                _1: () => {
                                                  const effArgument$6 = /* @__PURE__ */ ((composeArgument$1) => /* @__PURE__ */ report(/* @__PURE__ */ describe(composeArgument$1)))(composeArgument);
                                                  const value$1 = effArgument$6();
                                                  return {
                                                    tag: "Pure",
                                                    _1: value$1
                                                  };
                                                }
                                              };
                                            }
                                          };
                                        }
                                      };
                                    };
                                    const effArgument$4 = /* @__PURE__ */ $function$1($function$2($result$1));
                                    const join = ($unit$1) => {
                                      const effArgument$7 = Iris_Effect_Deferred.complete(gate)(Data_Unit.unit);
                                      const $value = {
                                        tag: "Bind",
                                        _1: effArgument$7(environment),
                                        _2: ($boolean) => {
                                          return {
                                            tag: "Run",
                                            _1: () => {
                                              const effArgument$8 = Iris_Effect_Deferred.await(gate);
                                              return {
                                                tag: "Bind",
                                                _1: effArgument$8(environment),
                                                _2: ($unit$2) => {
                                                  return {
                                                    tag: "Run",
                                                    _1: () => {
                                                      const effArgument$9 = Iris_Effect_Eff.kill(waiter);
                                                      return {
                                                        tag: "Bind",
                                                        _1: effArgument$9(environment),
                                                        _2: ($unit$3) => {
                                                          return {
                                                            tag: "Run",
                                                            _1: () => {
                                                              const effArgument$10 = Iris_Effect_Eff.await(waiter);
                                                              return {
                                                                tag: "Bind",
                                                                _1: effArgument$10(environment),
                                                                _2: (composeArgument$2) => {
                                                                  return {
                                                                    tag: "Run",
                                                                    _1: () => {
                                                                      const effArgument$11 = /* @__PURE__ */ ((composeArgument$3) => /* @__PURE__ */ report(/* @__PURE__ */ describe(composeArgument$3)))(composeArgument$2);
                                                                      const value$2 = effArgument$11();
                                                                      return {
                                                                        tag: "Pure",
                                                                        _1: value$2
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
                                      return () => {
                                        return $value;
                                      };
                                    };
                                    if (another) {
                                      return {
                                        tag: "Bind",
                                        _1: effArgument$4(environment),
                                        _2: (value$3) => ({
                                          tag: "Run",
                                          _1: () => (/* @__PURE__ */ join(value$3))()
                                        })
                                      };
                                    } else {
                                      return (/* @__PURE__ */ join(Data_Unit.unit))();
                                    }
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
      })((composeArgument$4) => /* @__PURE__ */ report(/* @__PURE__ */ describe(composeArgument$4)));
      return () => {
        $action();
        return Data_Unit.unit;
      };
    };
  };
}
export const joinInterrupted = /* @__PURE__ */ interrupt(Iris_Effect_Eff.join);
export const awaitInterrupted = /* @__PURE__ */ (() => {
  const composeOuter = /* @__PURE__ */ Data_Functor.void(Iris_Effect_Eff.functorEff);
  const $result = (composeArgument) => /* @__PURE__ */ composeOuter(/* @__PURE__ */ Iris_Effect_Eff.await(composeArgument));
  return interrupt($result);
})();
