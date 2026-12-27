import * as Data_Function from "../Data.Function/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function $Bind($value0, $value1) {
  return {
    tag: "Bind",
    _1: $value0,
    _2: $value1
  };
}
function $Run($value0) {
  return {
    tag: "Run",
    _1: $value0
  };
}
function waiters(environment) {
  return /* @__PURE__ */ $Run(() => {
    return /* @__PURE__ */ $Bind(Iris_Effect_Deferred.new(environment), (gate) => {
      return /* @__PURE__ */ $Run(() => {
        const wait = Iris_Effect_Deferred.await(gate);
        const effArgument = Iris_Effect_Eff.fork(wait);
        return /* @__PURE__ */ $Bind(effArgument(environment), (first) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$1 = Iris_Effect_Eff.fork(wait);
            return /* @__PURE__ */ $Bind(effArgument$1(environment), (interrupted) => {
              return /* @__PURE__ */ $Run(() => {
                const effArgument$2 = Iris_Effect_Eff.fork(wait);
                return /* @__PURE__ */ $Bind(effArgument$2(environment), (last) => {
                  return /* @__PURE__ */ $Run(() => {
                    const effArgument$3 = Iris_Effect_Eff.kill(interrupted);
                    return /* @__PURE__ */ $Bind(effArgument$3(environment), ($unit) => {
                      return /* @__PURE__ */ $Run(() => {
                        const effArgument$4 = Iris_Effect_Deferred.complete(gate)(42 | 0);
                        return /* @__PURE__ */ $Bind(effArgument$4(environment), (won) => {
                          return /* @__PURE__ */ $Run(() => {
                            const effArgument$5 = Iris_Effect_Deferred.complete(gate)(99 | 0);
                            return /* @__PURE__ */ $Bind(effArgument$5(environment), (lost) => {
                              return /* @__PURE__ */ $Run(() => {
                                const effArgument$6 = Iris_Effect_Eff.await(interrupted);
                                return /* @__PURE__ */ $Bind(effArgument$6(environment), (section134) => {
                                  return /* @__PURE__ */ $Run(() => {
                                    if (section134 === "Cancelled") {
                                      return (/* @__PURE__ */ (($unit$1) => {
                                        const effArgument$7 = Iris_Effect_Eff.join(first);
                                        const $value = /* @__PURE__ */ $Bind(effArgument$7(environment), (a) => {
                                          return /* @__PURE__ */ $Run(() => {
                                            const effArgument$8 = Iris_Effect_Eff.join(last);
                                            return /* @__PURE__ */ $Bind(effArgument$8(environment), (b) => {
                                              return /* @__PURE__ */ $Run(() => {
                                                return /* @__PURE__ */ $Bind(wait(environment), (late) => ({
                                                  tag: "Pure",
                                                  _1: {
                                                    won,
                                                    lost,
                                                    first: a,
                                                    last: b,
                                                    late
                                                  }
                                                }));
                                              });
                                            });
                                          });
                                        });
                                        return () => {
                                          return $value;
                                        };
                                      })(Data_Unit.unit))();
                                    }
                                    return {
                                      tag: "Throw",
                                      _1: "waiter survived"
                                    };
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
}
export function run(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(waiters)(report));
}
export function register(save) {
  return (report) => {
    const $function = Data_Functor.void(Effect.functorEffect);
    const $function$1 = Iris_Effect_Eff.run((environment) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(Iris_Effect_Deferred.new(environment), (gate) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument = save(Iris_Effect_Deferred.completeEffect(gate)(42 | 0));
            const $unit = effArgument();
            const effArgument$1 = Iris_Effect_Deferred.await(gate);
            const wait = (environment$1) => {
              return /* @__PURE__ */ $Run(() => {
                return /* @__PURE__ */ $Bind(effArgument$1(environment$1), (composeArgument) => {
                  return /* @__PURE__ */ $Run(() => {
                    const effArgument$2 = /* @__PURE__ */ report(composeArgument);
                    const value = effArgument$2();
                    return {
                      tag: "Pure",
                      _1: value
                    };
                  });
                });
              });
            };
            const effArgument$3 = Iris_Effect_Eff.fork(wait);
            return /* @__PURE__ */ $Bind(effArgument$3(environment), ($fiber) => wait(environment));
          });
        });
      });
    });
    const $function$2 = Data_Function.const;
    const $value = Data_Unit.unit;
    return /* @__PURE__ */ $function($function$1($function$2(() => {
      return $value;
    })));
  };
}
