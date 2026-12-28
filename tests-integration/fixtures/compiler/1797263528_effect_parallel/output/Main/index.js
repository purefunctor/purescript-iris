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
      const effArgument = /* @__PURE__ */ Control_Parallel_Class.sequential(Iris_Effect_Eff.parallelEff)(/* @__PURE__ */ Control_Apply.apply(Iris_Effect_Eff.applyParEff)(/* @__PURE__ */ Data_Functor.map(Iris_Effect_Eff.functorParEff)(($unit) => ($unit$1) => Data_Unit.unit)(/* @__PURE__ */ parallelParEffServicesStringEffDictParallel(left)))(/* @__PURE__ */ parallelParEffServicesStringEffDictParallel(right)));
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
            return {
              tag: "Bind",
              _1: left(environment),
              _2: (mappedValue) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const appliedFunction = (($unit) => ($unit$1) => Data_Unit.unit)(mappedValue);
                    return {
                      tag: "Bind",
                      _1: right(environment),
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
    const { _1: defect } = section207;
    return Effect_Exception.message(defect);
  }
  throw $runtime.patternFailure();
}
function start(report) {
  return (program) => {
    return Iris_Effect_Eff.run(program)((composeArgument) => /* @__PURE__ */ report(/* @__PURE__ */ describeExit(composeArgument)));
  };
}
function pending(report) {
  return (resumeReference) => {
    return (cleanup) => {
      return Iris_Effect_Eff.async((callback) => {
        const $action = report("waiting");
        return () => {
          const $unit = $action();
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
    const $value = Data_Unit.unit;
    const $value$1 = () => {
      return $value;
    };
    return () => {
      const resumeReference = { value: $value$1 };
      const waiting = pending(report)(resumeReference)(mark(report)("cancel"));
      const $action = start(report)(combine(waiting)(mark(report)("ready"))(mark(report)("use")));
      const $fiber = $action();
      const $action$1 = report("resume");
      const $unit = $action$1();
      const $function = Control_Bind.join(Effect.bindEffect);
      return (/* @__PURE__ */ $function(() => {
        return resumeReference.value;
      }))();
    };
  };
}
function waitingBeside(waitingOnLeft) {
  return (failure) => {
    return (report) => {
      const $value = Data_Unit.unit;
      const $value$1 = () => {
        return $value;
      };
      return () => {
        const resumeReference = { value: $value$1 };
        const waiting = pending(report)(resumeReference)(mark(report)("cancel"));
        const use = mark(report)("use");
        return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(start(report)(waitingOnLeft ? concurrent(waiting)(failure)(use) : concurrent(failure)(waiting)(use))))();
      };
    };
  };
}
export function failingCanceler(report) {
  const $value = Data_Unit.unit;
  const $value$1 = () => {
    return $value;
  };
  return () => {
    const resumeReference = { value: $value$1 };
    const waiting = pending(report)(resumeReference)(die("cleanup"));
    return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(start(report)(concurrent(waiting)((environment) => ({
      tag: "Throw",
      _1: "bad"
    }))(mark(report)("use")))))();
  };
}
export function asyncLeftFailure(report) {
  const $value = Data_Unit.unit;
  const $value$1 = () => {
    return $value;
  };
  return () => {
    let failLeftReference = $value$1;
    const $value$2 = Data_Unit.unit;
    const $value$3 = () => {
      return $value$2;
    };
    const resumeReference = { value: $value$3 };
    const left = Iris_Effect_Eff.async((callback) => {
      const $value$4 = callback({
        tag: "Left",
        _1: "left"
      });
      return () => {
        failLeftReference = $value$4;
        return mark(report)("cancel left");
      };
    });
    const waiting = pending(report)(resumeReference)(mark(report)("cancel"));
    const $action = start(report)(concurrent(left)(waiting)(mark(report)("use")));
    const $fiber = $action();
    const $action$1 = report("fail left");
    const $unit = $action$1();
    const $function = Control_Bind.join(Effect.bindEffect);
    return (/* @__PURE__ */ $function(() => {
      return failLeftReference;
    }))();
  };
}
export function killPendingBranches(report) {
  const $value = Data_Unit.unit;
  const $value$1 = () => {
    return $value;
  };
  return () => {
    const resumeReference = { value: $value$1 };
    const first = pending(report)(resumeReference)(mark(report)("cancel first"));
    const second = pending(report)(resumeReference)(mark(report)("cancel second"));
    const $action = start(report)(concurrent(first)(second)(mark(report)("use")));
    const fiber = $action();
    const $action$1 = report("kill");
    const $unit = $action$1();
    const $function = Data_Functor.void(Effect.functorEffect);
    const $function$1 = Iris_Effect_Fiber.killFiber(fiber);
    const $value$2 = Data_Unit.unit;
    return (/* @__PURE__ */ $function($function$1(() => {
      return $value$2;
    })))();
  };
}
const parallelParEffServicesStringEffDictParallel = /* @__PURE__ */ Control_Parallel_Class.parallel(Iris_Effect_Eff.parallelEff);
export const resumeSerial = resumeWith(serial);
export const resumeConcurrent = resumeWith(concurrent);
export const failureCancelsLeft = waitingBeside(true)((environment) => ({
  tag: "Throw",
  _1: "bad"
}));
export const failureCancelsRight = waitingBeside(false)((environment) => ({
  tag: "Throw",
  _1: "bad"
}));
export const defectCancelsLeft = waitingBeside(true)(die("broken"));
export const defectCancelsRight = waitingBeside(false)(die("broken"));
