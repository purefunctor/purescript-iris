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
    const $action = Iris_Effect_Eff.run(action)((composeArgument) => report(describe(composeArgument)));
    return () => {
      $action();
      return Data_Unit.unit;
    };
  };
}
export function pending(report) {
  return (label) => {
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
    return Iris_Effect_Eff.finally($result)(Iris_Effect_Eff.async(($function) => {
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
  const winner = Data_Functor.map(Iris_Effect_Eff.functorEff)(($b) => "left")(Iris_Effect_Eff.fork(pending(report)("child")));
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
  const $action = Iris_Effect_Eff.run(action)((composeArgument) => report(describe(composeArgument)));
  return () => {
    const fiber = $action();
    const $action$1 = Iris_Effect_Fiber.killFiber(fiber)(report("done"));
    $action$1();
    return Data_Unit.unit;
  };
}
export const defect = (() => {
  const effArgument = Effect_Exception.throwException(Effect_Exception.error("broken"));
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
  return run(Iris_Effect_Concurrent.race($result)((environment$1) => ({
    tag: "Pure",
    _1: "late"
  })));
})();
export const losingDefect = (() => {
  const $function = Iris_Effect_Concurrent.race((environment) => ({
    tag: "Pure",
    _1: "first"
  }));
  const effArgument = Effect_Exception.throwException(Effect_Exception.error("late"));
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
export const cleanupDefect = (() => {
  const effArgument = Effect_Exception.throwException(Effect_Exception.error("cleanup"));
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
  const loser = Iris_Effect_Eff.finally($result)(Data_Functor.map(Iris_Effect_Eff.functorEff)(($b) => "late")(/* @__PURE__ */ Iris_Effect_Time.sleep(6e4 | 0)));
  return run(Iris_Effect_Concurrent.race((environment$1) => ({
    tag: "Pure",
    _1: "first"
  }))(loser));
})();
export const cancelled = (() => {
  const effArgument = Iris_Effect_Eff.fork(Data_Functor.map(Iris_Effect_Eff.functorEff)(($b) => "late")(/* @__PURE__ */ Iris_Effect_Time.sleep(6e4 | 0)));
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
                const effArgument$1 = ($environment) => {
                  return Iris_Effect_Fiber.killStep(fiber);
                };
                return {
                  tag: "Bind",
                  _1: effArgument$1(environment),
                  _2: ($unit) => Iris_Effect_Concurrent.race(Iris_Effect_Eff.join(fiber))(Data_Functor.map(Iris_Effect_Eff.functorEff)(($b$1) => "late")(Iris_Effect_Time.sleep(6e4 | 0)))(environment)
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
