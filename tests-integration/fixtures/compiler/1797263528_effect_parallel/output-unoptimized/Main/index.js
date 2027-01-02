import * as $runtime from "../runtime.js";
import * as Control_Apply from "../Control.Apply/index.js";
import * as Control_Bind from "../Control.Bind/index.js";
import * as Control_Parallel_Class from "../Control.Parallel.Class/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
import * as Iris_Effect_Fiber from "../Iris.Effect.Fiber/index.js";
export function concurrent(left) {
  return (right) => {
    return (use) => {
      const effArgument = Control_Parallel_Class.sequential(Iris_Effect_Eff.parallelEff)(Control_Apply.apply(Iris_Effect_Eff.applyParEff)(Data_Functor.map(Iris_Effect_Eff.functorParEff)(($unit) => ($unit$1) => Data_Unit.unit)(parallelParEffServicesStringEffDictParallel(left)))(parallelParEffServicesStringEffDictParallel(right)));
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument(environment),
              _2: ($unit$2) => use(environment)
            };
          }
        };
      };
    };
  };
}
export function serial(left) {
  return (right) => {
    return (use) => {
      return (environment) => {
        return {
          tag: "Run",
          _1: () => {
            const environment$1 = environment;
            const environment$2 = environment$1;
            return {
              tag: "Bind",
              _1: left(environment$2),
              _2: (mappedValue) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const appliedFunction = (($unit) => ($unit$1) => Data_Unit.unit)(mappedValue);
                    return {
                      tag: "Bind",
                      _1: right(environment$1),
                      _2: (appliedArgument) => {
                        return {
                          tag: "Run",
                          _1: () => {
                            const $unit$2 = appliedFunction(appliedArgument);
                            return use(environment);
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
    };
  };
}
function mark(report) {
  return (label) => {
    const effArgument = report(label);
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
function die(defect) {
  const effArgument = Effect_Exception.throw(defect);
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
function describeExit(section207) {
  if (section207.tag === "Succeeded") {
    return "Succeeded";
  }
  if (section207.tag === "Failed") {
    return "Failed";
  }
  if (section207 === "Cancelled") {
    return "Cancelled";
  }
  if (section207.tag === "Died") {
    return Effect_Exception.message(section207._1);
  }
  throw $runtime.patternFailure();
}
function start(report) {
  return (program) => {
    return Iris_Effect_Eff.run(program)((composeArgument) => report(describeExit(composeArgument)));
  };
}
function pending(report) {
  return (resumeReference) => {
    return (cleanup) => {
      return Iris_Effect_Eff.async((callback) => {
        const $action = report("waiting");
        return () => {
          $action();
          const $value = callback({
            tag: "Right",
            _1: Data_Unit.unit
          });
          resumeReference.value = $value;
          return cleanup;
        };
      });
    };
  };
}
function resumeWith(combine) {
  return (report) => {
    const $value = () => {
      return Data_Unit.unit;
    };
    return () => {
      const resumeReference = { value: $value };
      const waiting = pending(report)(resumeReference)(mark(report)("cancel"));
      const $action = start(report)(combine(waiting)(mark(report)("ready"))(mark(report)("use")));
      $action();
      const $action$1 = report("resume");
      $action$1();
      const $function = Control_Bind.join(Effect.bindEffect);
      return $function(() => {
        return resumeReference.value;
      })();
    };
  };
}
function waitingBeside(waitingOnLeft) {
  return (failure) => {
    return (report) => {
      const $value = () => {
        return Data_Unit.unit;
      };
      return () => {
        const resumeReference = { value: $value };
        const waiting = pending(report)(resumeReference)(mark(report)("cancel"));
        const use = mark(report)("use");
        const $action = start(report)(waitingOnLeft ? concurrent(waiting)(failure)(use) : concurrent(failure)(waiting)(use));
        $action();
        return Data_Unit.unit;
      };
    };
  };
}
export function failingCanceler(report) {
  const $value = () => {
    return Data_Unit.unit;
  };
  return () => {
    const resumeReference = { value: $value };
    const waiting = pending(report)(resumeReference)(die("cleanup"));
    const $action = start(report)(concurrent(waiting)((environment) => ({
      tag: "Throw",
      _1: "bad"
    }))(mark(report)("use")));
    $action();
    return Data_Unit.unit;
  };
}
export function asyncLeftFailure(report) {
  const $value = () => {
    return Data_Unit.unit;
  };
  return () => {
    let failLeftReference = $value;
    const $value$1 = () => {
      return Data_Unit.unit;
    };
    const resumeReference = { value: $value$1 };
    const left = Iris_Effect_Eff.async((callback) => {
      const $value$2 = callback({
        tag: "Left",
        _1: "left"
      });
      return () => {
        failLeftReference = $value$2;
        return mark(report)("cancel left");
      };
    });
    const waiting = pending(report)(resumeReference)(mark(report)("cancel"));
    const $action = start(report)(concurrent(left)(waiting)(mark(report)("use")));
    $action();
    const $action$1 = report("fail left");
    $action$1();
    const $function = Control_Bind.join(Effect.bindEffect);
    return $function(() => {
      return failLeftReference;
    })();
  };
}
export function killPendingBranches(report) {
  const $value = () => {
    return Data_Unit.unit;
  };
  return () => {
    const resumeReference = { value: $value };
    const first = pending(report)(resumeReference)(mark(report)("cancel first"));
    const second = pending(report)(resumeReference)(mark(report)("cancel second"));
    const $action = start(report)(concurrent(first)(second)(mark(report)("use")));
    const fiber = $action();
    const $action$1 = report("kill");
    $action$1();
    const $function = Iris_Effect_Fiber.killFiber(fiber);
    const $action$2 = $function(() => {
      return Data_Unit.unit;
    });
    $action$2();
    return Data_Unit.unit;
  };
}
const parallelParEffServicesStringEffDictParallel = /* @__PURE__ */ Control_Parallel_Class.parallel(Iris_Effect_Eff.parallelEff);
export const resumeSerial = /* @__PURE__ */ resumeWith(serial);
export const resumeConcurrent = /* @__PURE__ */ resumeWith(concurrent);
export const failureCancelsLeft = /* @__PURE__ */ waitingBeside(true)((environment) => ({
  tag: "Throw",
  _1: "bad"
}));
export const failureCancelsRight = /* @__PURE__ */ waitingBeside(false)((environment) => ({
  tag: "Throw",
  _1: "bad"
}));
export const defectCancelsLeft = waitingBeside(true)(die("broken"));
export const defectCancelsRight = waitingBeside(false)(die("broken"));
