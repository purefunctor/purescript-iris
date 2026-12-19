import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Environment from "../Iris.Effect.Environment/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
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
function killSelf(fiber) {
  const $function = Data_Functor.void(Effect.functorEffect);
  const $function$1 = Iris_Effect_Fiber.killFiber(fiber);
  const $value = Data_Unit.unit;
  const effArgument = /* @__PURE__ */ $function($function$1(() => {
    return $value;
  }));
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
function withSelf(report) {
  return (body) => {
    const $function = Data_Functor.void(Effect.functorEffect);
    const $function$1 = Iris_Effect_Eff.launch({ onUncaught: (failure) => report("uncaught " + failure) })(Iris_Effect_Environment.none);
    const effArgument = () => {
      return { value: "Nothing" };
    };
    const $result = (environment) => {
      return {
        tag: "Run",
        _1: () => {
          const self = effArgument();
          const $function$2 = Iris_Effect_Eff.fork;
          const effArgument$2 = Iris_Effect_Eff.async((callback) => {
            const $action = later(callback({
              tag: "Right",
              _1: Data_Unit.unit
            }));
            return () => {
              const $unit = $action();
              return (environment$1) => ({
                tag: "Pure",
                _1: Data_Unit.unit
              });
            };
          });
          const $result$1 = (environment$2) => {
            return {
              tag: "Run",
              _1: () => {
                return {
                  tag: "Bind",
                  _1: effArgument$2(environment$2),
                  _2: ($unit$1) => {
                    return {
                      tag: "Run",
                      _1: () => {
                        const effArgument$3 = () => {
                          return self.value;
                        };
                        const found = effArgument$3();
                        if (found.tag === "Just") {
                          const { _1: me } = found;
                          return body(me)(environment$2);
                        }
                        if (found === "Nothing") {
                          return say(report)("missing fiber")(environment$2);
                        }
                        throw new Error("Pattern match failure");
                      }
                    };
                  }
                };
              }
            };
          };
          const effArgument$1 = $function$2($result$1);
          return {
            tag: "Bind",
            _1: effArgument$1(environment),
            _2: (fiber) => {
              return {
                tag: "Run",
                _1: () => {
                  const $value = {
                    tag: "Just",
                    _1: fiber
                  };
                  const effArgument$4 = () => {
                    self.value = $value;
                    return Data_Unit.unit;
                  };
                  const $unit$2 = effArgument$4();
                  const effArgument$5 = Iris_Effect_Eff.await(fiber);
                  return {
                    tag: "Bind",
                    _1: effArgument$5(environment),
                    _2: (exit) => {
                      const $function$3 = say(report);
                      let $result$2;
                      $case: {
                        if (exit.tag === "Succeeded") {
                          $result$2 = "succeeded";
                          break $case;
                        }
                        if (exit.tag === "Failed") {
                          const { _1: failure$1 } = exit;
                          $result$2 = "failed " + failure$1;
                          break $case;
                        }
                        if (exit === "Cancelled") {
                          $result$2 = "cancelled";
                          break $case;
                        }
                        if (exit.tag === "Died") {
                          $result$2 = "died";
                          break $case;
                        }
                        throw new Error("Pattern match failure");
                      }
                      return $function$3($result$2)(environment);
                    }
                  };
                }
              };
            }
          };
        }
      };
    };
    return /* @__PURE__ */ $function($function$1($result));
  };
}
export function insideCatch(report) {
  return withSelf(report)((me) => {
    const effArgument = say(report)("before kill");
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: {
              tag: "Catch",
              _1: {
                tag: "Run",
                _1: () => {
                  return {
                    tag: "Bind",
                    _1: effArgument(environment),
                    _2: ($unit) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$1 = killSelf(me);
                          return {
                            tag: "Bind",
                            _1: effArgument$1(environment),
                            _2: ($unit$1) => say(report)("after kill")(environment)
                          };
                        }
                      };
                    }
                  };
                }
              },
              _2: (caughtError) => {
                return {
                  tag: "Run",
                  _1: () => {
                    return say(report)("caught " + caughtError)(environment);
                  }
                };
              }
            },
            _2: ($unit$2) => say(report)("after catch")(environment)
          };
        }
      };
    };
  });
}
export function beforeImmediateCallback(report) {
  return withSelf(report)((me) => {
    const effArgument = say(report)("before kill");
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: ($unit) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$1 = killSelf(me);
                  return {
                    tag: "Bind",
                    _1: effArgument$1(environment),
                    _2: ($unit$1) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const effArgument$2 = Iris_Effect_Eff.async((callback) => {
                            const $action = callback({
                              tag: "Right",
                              _1: 5 | 0
                            });
                            return () => {
                              const $unit$2 = $action();
                              return (environment$1) => ({
                                tag: "Pure",
                                _1: Data_Unit.unit
                              });
                            };
                          });
                          return {
                            tag: "Bind",
                            _1: effArgument$2(environment),
                            _2: (value) => say(report)("after callback " + /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(value))(environment)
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
  });
}
export function beforeSuspension(report) {
  return withSelf(report)((me) => {
    const effArgument = killSelf(me);
    return (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: ($unit) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$1 = Iris_Effect_Eff.async(($function) => {
                    const $value = say(report)("canceler");
                    return () => {
                      return $value;
                    };
                  });
                  return {
                    tag: "Bind",
                    _1: effArgument$1(environment),
                    _2: ($argument0) => say(report)("resumed")(environment)
                  };
                }
              };
            }
          };
        }
      };
    };
  });
}
const later = $foreign["later"];
