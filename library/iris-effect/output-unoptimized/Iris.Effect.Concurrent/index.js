import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
export function race(left) {
  return (right) => {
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
                  const environment$1 = environment;
                  return {
                    tag: "Bind",
                    _1: effArgument$1(environment$1),
                    _2: (rightFiber) => {
                      return {
                        tag: "Run",
                        _1: () => {
                          const environment$2 = environment$1;
                          return {
                            tag: "Bind",
                            _1: Iris_Effect_Deferred.new(environment$2),
                            _2: (winner) => {
                              return {
                                tag: "Run",
                                _1: () => {
                                  const $value = () => {
                                    return Data_Unit.unit;
                                  };
                                  const effArgument$2 = () => {
                                    return { value: $value };
                                  };
                                  const environment$3 = environment$2;
                                  const onCancel = effArgument$2();
                                  const preserveDefect = (consume) => {
                                    return () => {
                                      const section122 = consume();
                                      if (section122.tag === "Died") {
                                        const { _1: defect } = section122;
                                        return Effect_Exception.throwException(defect)();
                                      }
                                      return Data_Unit.unit;
                                    };
                                  };
                                  const settle = (consume$1) => {
                                    const $action = Iris_Effect_Deferred.completeEffect(winner)(consume$1);
                                    return () => {
                                      const won = $action();
                                      const $value$1 = preserveDefect(consume$1);
                                      if (won) {
                                        onCancel.value = $value$1;
                                      }
                                      return Data_Unit.unit;
                                    };
                                  };
                                  const $function = Control_Bind.join(Effect.bindEffect);
                                  const effArgument$3 = $function(() => {
                                    return onCancel.value;
                                  });
                                  const $result$1 = (environment$4) => {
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
                                  };
                                  const $function$1 = Iris_Effect_Eff.finally($result$1);
                                  const effArgument$4 = Iris_Effect_Fiber.watchFiber(leftFiber)(settle);
                                  const $result$2 = (environment$5) => {
                                    return {
                                      tag: "Run",
                                      _1: () => {
                                        effArgument$4();
                                        const effArgument$5 = Iris_Effect_Fiber.watchFiber(rightFiber)(settle);
                                        const environment$6 = environment$5;
                                        effArgument$5();
                                        const effArgument$6 = Iris_Effect_Deferred.await(winner);
                                        const environment$7 = environment$6;
                                        return {
                                          tag: "Bind",
                                          _1: effArgument$6(environment$7),
                                          _2: (consume$2) => {
                                            return {
                                              tag: "Run",
                                              _1: () => {
                                                const $value$2 = () => {
                                                  return Data_Unit.unit;
                                                };
                                                const effArgument$7 = () => {
                                                  onCancel.value = $value$2;
                                                  return Data_Unit.unit;
                                                };
                                                const environment$8 = environment$7;
                                                effArgument$7();
                                                const environment$9 = environment$8;
                                                const bindValue = consume$2();
                                                return Iris_Effect_Eff.fromExit(bindValue)(environment$9);
                                              }
                                            };
                                          }
                                        };
                                      }
                                    };
                                  };
                                  return $function$1($result$2)(environment$3);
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
    return Iris_Effect_Eff.supervise($result);
  };
}
