import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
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
export function race(left) {
  return (right) => {
    const $function = Iris_Effect_Eff.supervise;
    const effArgument = Iris_Effect_Eff.fork(left);
    const $result = (environment) => {
      return /* @__PURE__ */ $Run(() => {
        return /* @__PURE__ */ $Bind(effArgument(environment), (leftFiber) => {
          return /* @__PURE__ */ $Run(() => {
            const effArgument$1 = Iris_Effect_Eff.fork(right);
            return /* @__PURE__ */ $Bind(effArgument$1(environment), (rightFiber) => {
              return /* @__PURE__ */ $Run(() => {
                return /* @__PURE__ */ $Bind(Iris_Effect_Deferred.new(environment), (winner) => {
                  return /* @__PURE__ */ $Run(() => {
                    const $value = Data_Unit.unit;
                    const $value$1 = () => {
                      return $value;
                    };
                    const effArgument$2 = () => {
                      return { value: $value$1 };
                    };
                    const onCancel = effArgument$2();
                    const settle = (consume) => {
                      const $action = Iris_Effect_Deferred.completeEffect(winner)(consume);
                      return () => {
                        const won = $action();
                        const $value$2 = ((consume$1) => {
                          return () => {
                            const section122 = consume$1();
                            if (section122.tag === "Died") {
                              const { _1: defect } = section122;
                              return Effect_Exception.throwException(defect)();
                            }
                            return Data_Unit.unit;
                          };
                        })(consume);
                        if (won) {
                          onCancel.value = $value$2;
                        }
                        return Data_Unit.unit;
                      };
                    };
                    const $function$1 = Iris_Effect_Eff.finally;
                    const $function$2 = Control_Bind.join(Effect.bindEffect);
                    const effArgument$3 = /* @__PURE__ */ $function$2(() => {
                      return onCancel.value;
                    });
                    const $result$1 = (environment$1) => {
                      return /* @__PURE__ */ $Run(() => {
                        const value = effArgument$3();
                        return {
                          tag: "Pure",
                          _1: value
                        };
                      });
                    };
                    const $function$3 = $function$1($result$1);
                    const effArgument$4 = Iris_Effect_Fiber.watchFiber(leftFiber)(settle);
                    const $result$2 = (environment$2) => {
                      return /* @__PURE__ */ $Run(() => {
                        const $effect = effArgument$4();
                        const effArgument$5 = Iris_Effect_Fiber.watchFiber(rightFiber)(settle);
                        const $effect$1 = effArgument$5();
                        const effArgument$6 = Iris_Effect_Deferred.await(winner);
                        return /* @__PURE__ */ $Bind(effArgument$6(environment$2), (consume$2) => {
                          return /* @__PURE__ */ $Run(() => {
                            const $value$3 = Data_Unit.unit;
                            const $value$4 = () => {
                              return $value$3;
                            };
                            const effArgument$7 = () => {
                              onCancel.value = $value$4;
                              return Data_Unit.unit;
                            };
                            const $unit = effArgument$7();
                            const bindValue = consume$2();
                            return Iris_Effect_Eff.fromExit(bindValue)(environment$2);
                          });
                        });
                      });
                    };
                    return $function$3($result$2)(environment);
                  });
                });
              });
            });
          });
        });
      });
    };
    return $function($result);
  };
}
