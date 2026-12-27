import * as Control_Apply from "../Control.Apply/index.js";
import "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Concurrent from "../Iris.Effect.Concurrent/index.js";
import * as Iris_Effect_Deferred from "../Iris.Effect.Deferred/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Time from "../Iris.Effect.Time/index.js";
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
function observe(action) {
  return (report) => {
    const $action = Iris_Effect_Eff.run(action)((section93) => {
      if (section93 === "Cancelled") {
        return report("cancelled");
      }
      if (section93.tag === "Died") {
        const { _1: defect } = section93;
        return report(Effect_Exception.message(defect));
      }
      return report("unexpected");
    });
    return () => {
      $action();
      return Data_Unit.unit;
    };
  };
}
export function duringStartup(report) {
  return observe((environment) => {
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Bind(Iris_Effect_Deferred.new(environment), (parent) => {
        return /* @__PURE__ */ $Run(() => {
          const $function = Iris_Effect_Eff.fork;
          const effArgument$1 = Iris_Effect_Deferred.await(parent);
          const $result = (environment$1) => {
            return /* @__PURE__ */ $Run(() => {
              return /* @__PURE__ */ $Bind(effArgument$1(environment$1), (self) => {
                return /* @__PURE__ */ $Run(() => {
                  const effArgument$2 = /* @__PURE__ */ Control_Apply.applySecond(Effect.applyEffect)(report("cleanup"))(Effect_Exception.throw("startup"));
                  return Iris_Effect_Concurrent.race(Iris_Effect_Eff.finally((environment$2) => {
                    return /* @__PURE__ */ $Run(() => {
                      const value = effArgument$2();
                      return {
                        tag: "Pure",
                        _1: value
                      };
                    });
                  })(Iris_Effect_Time.sleep(6e4 | 0)))(Iris_Effect_Eff.kill(self))(environment$1);
                });
              });
            });
          };
          const effArgument = $function($result);
          return /* @__PURE__ */ $Bind(effArgument(environment), (racer) => {
            return /* @__PURE__ */ $Run(() => {
              const effArgument$3 = Iris_Effect_Deferred.complete(parent)(racer);
              return /* @__PURE__ */ $Bind(effArgument$3(environment), ($boolean) => Iris_Effect_Eff.join(racer)(environment));
            });
          });
        });
      });
    });
  })(report);
}
export const beforeResume = /* @__PURE__ */ (() => {
  return /* @__PURE__ */ observe((environment) => {
    return /* @__PURE__ */ $Run(() => {
      return /* @__PURE__ */ $Bind(Iris_Effect_Deferred.new(environment), (gate) => {
        return /* @__PURE__ */ $Run(() => {
          const effArgument = Iris_Effect_Deferred.await(gate);
          const effArgument$1 = Effect_Exception.throw("winner");
          const effArgument$2 = Iris_Effect_Eff.fork(Iris_Effect_Concurrent.race((environment$1) => {
            return /* @__PURE__ */ $Run(() => {
              return /* @__PURE__ */ $Bind(effArgument(environment$1), (firstValue) => {
                return /* @__PURE__ */ $Run(() => {
                  const secondValue = effArgument$1();
                  return {
                    tag: "Pure",
                    _1: secondValue
                  };
                });
              });
            });
          })(Iris_Effect_Time.sleep(6e4 | 0)));
          return /* @__PURE__ */ $Bind(effArgument$2(environment), (racer) => {
            return /* @__PURE__ */ $Run(() => {
              const effArgument$3 = Iris_Effect_Deferred.complete(gate)(Data_Unit.unit);
              return /* @__PURE__ */ $Bind(effArgument$3(environment), ($boolean) => {
                return /* @__PURE__ */ $Run(() => {
                  const effArgument$4 = Iris_Effect_Deferred.await(gate);
                  return /* @__PURE__ */ $Bind(effArgument$4(environment), ($unit) => {
                    return /* @__PURE__ */ $Run(() => {
                      const effArgument$5 = Iris_Effect_Eff.kill(racer);
                      return /* @__PURE__ */ $Bind(effArgument$5(environment), ($unit$1) => Iris_Effect_Eff.join(racer)(environment));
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
})();
