import * as $runtime from "../runtime.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Concurrent from "../Iris.Effect.Concurrent/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
import * as Iris_Effect_Time from "../Iris.Effect.Time/index.js";
export function describe(section74) {
  if (section74.tag === "Succeeded") {
    return section74._1;
  }
  if (section74.tag === "Failed") {
    return "failed: " + section74._1;
  }
  if (section74.tag === "Died") {
    return "died: " + Effect_Exception.message(section74._1);
  }
  if (section74 === "Cancelled") {
    return "cancelled";
  }
  throw $runtime.patternFailure();
}
export function run(action) {
  return (report) => {
    const $action = Iris_Effect_Eff.run(action)((composeArgument) => /* @__PURE__ */ report(/* @__PURE__ */ describe(composeArgument)));
    return () => {
      $action();
      return Data_Unit.unit;
    };
  };
}
export function pending(report) {
  return (label) => {
    const $function = Iris_Effect_Eff.finally;
    const effArgument = Iris_Effect_Time.sleep(0 | 0);
    const effArgument$1 = report(label);
    const $result = (environment) => {
      return {
        tag: "Run",
        _1: () => {
          return {
            tag: "Bind",
            _1: effArgument(environment),
            _2: (firstValue) => {
              return {
                tag: "Run",
                _1: () => {
                  const secondValue = effArgument$1();
                  return {
                    tag: "Pure",
                    _1: secondValue
                  };
                }
              };
            }
          };
        }
      };
    };
    return $function($result)(Iris_Effect_Eff.async(($function$1) => {
      const effArgument$2 = report("cancel " + label);
      const $result$1 = (environment$1) => {
        return {
          tag: "Run",
          _1: () => {
            const value = effArgument$2();
            return {
              tag: "Pure",
              _1: value
            };
          }
        };
      };
      return () => {
        return $result$1;
      };
    }));
  };
}
export function leftWins(report) {
  const winner = /* @__PURE__ */ $specialized_Data_Functor_voidRight_0("left")(Iris_Effect_Eff.fork(pending(report)("child")));
  return run(Iris_Effect_Concurrent.race(winner)(pending(report)("right")))(report);
}
export function rightWins(report) {
  return run(Iris_Effect_Concurrent.race(pending(report)("left"))((environment) => ({
    tag: "Throw",
    _1: "right"
  })))(report);
}
export function interrupt(report) {
  const action = Iris_Effect_Concurrent.race(pending(report)("left"))(pending(report)("right"));
  const $action = Iris_Effect_Eff.run(action)((composeArgument) => /* @__PURE__ */ report(/* @__PURE__ */ describe(composeArgument)));
  return () => {
    const fiber = $action();
    const $action$1 = Iris_Effect_Fiber.killFiber(fiber)(report("done"));
    $action$1();
    return Data_Unit.unit;
  };
}
const $specialized_Data_Functor_voidRight_0 = /* @__PURE__ */ Data_Functor.voidRight(Iris_Effect_Eff.functorEff);
export const defect = /* @__PURE__ */ (() => {
  const $function = Iris_Effect_Concurrent.race;
  const effArgument = Effect_Exception.throw("broken");
  const $result = (environment) => {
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
  return run($function($result)((environment$1) => ({
    tag: "Pure",
    _1: "late"
  })));
})();
export const losingDefect = /* @__PURE__ */ (() => {
  const $function = Iris_Effect_Concurrent.race((environment) => ({
    tag: "Pure",
    _1: "first"
  }));
  const effArgument = Effect_Exception.throw("late");
  const $result = (environment$1) => {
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
  return run($function($result));
})();
export const cleanupDefect = /* @__PURE__ */ (() => {
  const $function = Iris_Effect_Eff.finally;
  const effArgument = Effect_Exception.throw("cleanup");
  const $result = (environment) => {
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
  const loser = $function($result)(/* @__PURE__ */ $specialized_Data_Functor_voidRight_0("late")(Iris_Effect_Time.sleep(6e4 | 0)));
  return run(Iris_Effect_Concurrent.race((environment$1) => ({
    tag: "Pure",
    _1: "first"
  }))(loser));
})();
export const cancelled = /* @__PURE__ */ (() => {
  const effArgument = Iris_Effect_Eff.fork(/* @__PURE__ */ $specialized_Data_Functor_voidRight_0("late")(Iris_Effect_Time.sleep(6e4 | 0)));
  const $result = (environment) => {
    return {
      tag: "Run",
      _1: () => {
        return {
          tag: "Bind",
          _1: effArgument(environment),
          _2: (fiber) => {
            return {
              tag: "Run",
              _1: () => {
                const effArgument$1 = Iris_Effect_Eff.kill(fiber);
                return {
                  tag: "Bind",
                  _1: effArgument$1(environment),
                  _2: ($unit) => Iris_Effect_Concurrent.race(Iris_Effect_Eff.join(fiber))(/* @__PURE__ */ $specialized_Data_Functor_voidRight_0("late")(Iris_Effect_Time.sleep(6e4 | 0)))(environment)
                };
              }
            };
          }
        };
      }
    };
  };
  return run($result);
})();
