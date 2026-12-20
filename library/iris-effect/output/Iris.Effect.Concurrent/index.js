import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Boolean from "../Data.Boolean/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
export function race(left) {
  return (right) => {
    const $function = Iris_Effect_Eff.supervise;
    const effArgument = Iris_Effect_Eff.fork(left);
    const $result = (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: (leftFiber) => {
              return {
                tag: "Run",
                _1: () => {
                  const effArgument$1 = Iris_Effect_Eff.fork(right);
                  return {
                    tag: "Bind",
                    _1: effArgument$1(environment),
                    _2: (rightFiber) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          return {
                            tag: "Bind",
                            _1: Iris_Effect_Deferred.new(environment),
                            _2: (winner) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const effArgument$2 = () => {
                                    return { value: "Nothing" };
                                  };
                                  const pendingDefect = effArgument$2();
                                  const settle = (exit) => {
                                    const $action = Iris_Effect_Deferred.completeEffect(winner)(exit);
                                    return () => {
                                      const won = $action();
                                      if (exit.tag === "Died") {
                                        const { _1: defect } = exit;
                                        if (won) {
                                          const $value = {
                                            tag: "Just",
                                            _1: defect
                                          };
                                          pendingDefect.value = $value;
                                          return Data_Unit.unit;
                                        }
                                        if (Data_Boolean.otherwise) {
                                          return Effect_Exception.throwException(defect)();
                                        }
                                      }
                                      return Data_Unit.unit;
                                    };
                                  };
                                  const $action$1 = Iris_Effect_Fiber.joinFiber(leftFiber)(settle);
                                  const effArgument$3 = () => {
                                    const detachLeft = $action$1();
                                    const $action$2 = Iris_Effect_Fiber.joinFiber(rightFiber)(settle);
                                    const detachRight = $action$2();
                                    return /* @__PURE__ */ Control_Apply.applySecond(Effect.applyEffect)(detachLeft)(detachRight);
                                  };
                                  return Iris_Effect_Eff.bracket((environment$1) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        const value = effArgument$3();
                                        return {
                                          tag: "Pure",
                                          _1: value
                                        };
                                      }
                                    };
                                  })((unsubscribe) => {
                                    const effArgument$4 = () => {
                                      const $unit = unsubscribe();
                                      const section233 = pendingDefect.value;
                                      if (section233.tag === "Just") {
                                        const { _1: defect$1 } = section233;
                                        return Effect_Exception.throwException(defect$1)();
                                      }
                                      if (section233 === "Nothing") {
                                        return Data_Unit.unit;
                                      }
                                      throw new Error("Pattern match failure");
                                    };
                                    return (environment$2) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          const value$1 = effArgument$4();
                                          return {
                                            tag: "Pure",
                                            _1: value$1
                                          };
                                        }
                                      };
                                    };
                                  })(($effect) => {
                                    const effArgument$5 = Iris_Effect_Deferred.await(winner);
                                    return (environment$3) => {
                                      return {
                                        tag: "Run",
                                        _1: () => {
                                          return {
                                            tag: "Bind",
                                            _1: effArgument$5(environment$3),
                                            _2: (exit$1) => {
                                              return {
                                                tag: "Run",
                                                _1: () => {
                                                  const effArgument$6 = () => {
                                                    pendingDefect.value = "Nothing";
                                                    return Data_Unit.unit;
                                                  };
                                                  const $unit$1 = effArgument$6();
                                                  return Iris_Effect_Eff.fromExit(exit$1)(environment$3);
                                                }
                                              };
                                            }
                                          };
                                        }
                                      };
                                    };
                                  })(environment);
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
    return $function($result);
  };
}
