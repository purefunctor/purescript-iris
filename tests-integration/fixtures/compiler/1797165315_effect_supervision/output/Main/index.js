import * as $runtime from "../runtime.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Iris_Effect_Eff from "../Iris.Effect.Eff/index.js";
function worker(cleanup) {
  return Iris_Effect_Eff.async(($function) => {
    return () => {
      return cleanup;
    };
  });
}
function scoped(first) {
  return (second) => {
    return (body) => {
      const $function = Iris_Effect_Eff.supervise;
      const effArgument = Iris_Effect_Eff.fork(worker(first));
      const $result = (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument(environment),
              _2: ($fiber) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const effArgument$1 = Iris_Effect_Eff.fork(Iris_Effect_Eff.fork(worker(second)));
                    return {
                      tag: "Bind",
                      _1: effArgument$1(environment),
                      _2: ($fiber$1) => body(environment)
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
  };
}
function nested(outer) {
  return (inner) => {
    return (between) => {
      const $function = Iris_Effect_Eff.supervise;
      const effArgument = Iris_Effect_Eff.fork(worker(outer));
      const $result = (environment) => {
        return {
          tag: "Run",
          _1: () => {
            return {
              tag: "Bind",
              _1: effArgument(environment),
              _2: ($fiber) => {
                return {
                  tag: "Run",
                  _1: () => {
                    const effArgument$1 = Iris_Effect_Eff.supervise(Iris_Effect_Eff.fork(worker(inner)));
                    return {
                      tag: "Bind",
                      _1: effArgument$1(environment),
                      _2: ($fiber$1) => between(environment)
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
function describeExit(section244) {
  if (section244.tag === "Succeeded") {
    return "Succeeded";
  }
  if (section244.tag === "Failed") {
    return "Failed";
  }
  if (section244.tag === "Died") {
    return "Died";
  }
  if (section244 === "Cancelled") {
    return "Cancelled";
  }
  throw $runtime.patternFailure();
}
function reportExit(report) {
  return (exit) => {
    return report(describeExit(exit));
  };
}
function pending(report) {
  return Iris_Effect_Eff.async(($function) => {
    const $value = mark(report)("body");
    return () => {
      return $value;
    };
  });
}
export function nestedSupervision(report) {
  return /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(nested(mark(report)("outer"))(mark(report)("inner"))(mark(report)("between")))(reportExit(report)));
}
export function killDetached(report) {
  return () => {
    let detachedReference = "Nothing";
    const $action = Iris_Effect_Eff.run(Iris_Effect_Eff.fork(pending(report)))((section421) => {
      if (section421.tag === "Succeeded") {
        const { _1: fiber } = section421;
        const $value = {
          tag: "Just",
          _1: fiber
        };
        return () => {
          detachedReference = $value;
          return Data_Unit.unit;
        };
      }
      const $value$1 = Data_Unit.unit;
      return () => {
        return $value$1;
      };
    });
    const $fiber = $action();
    const $action$1 = report("killing detached");
    const $unit = $action$1();
    const detached = detachedReference;
    if (detached.tag === "Just") {
      const { _1: fiber$1 } = detached;
      return (/* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(Iris_Effect_Eff.kill(fiber$1))(reportExit(report))))();
    }
    if (detached === "Nothing") {
      return report("missing detached fiber")();
    }
    throw $runtime.patternFailure();
  };
}
export function forkDuringCleanup(report) {
  const $function = Data_Functor.void(Effect.functorEffect);
  const forking = Iris_Effect_Eff.async(($function$1) => {
    const $value = /* @__PURE__ */ Data_Functor.void(Iris_Effect_Eff.functorEff)(Iris_Effect_Eff.fork(mark(report)("escaped")));
    return () => {
      return $value;
    };
  });
  const $result = Iris_Effect_Eff.run(Iris_Effect_Eff.supervise(/* @__PURE__ */ Data_Functor.void(Iris_Effect_Eff.functorEff)(Iris_Effect_Eff.fork(forking))))(reportExit(report));
  return /* @__PURE__ */ $function($result);
}
function cleanupAwaitingRelease(report) {
  return (releaseReference) => {
    return Iris_Effect_Eff.async((done) => {
      const $value = {
        tag: "Just",
        _1: done({
          tag: "Right",
          _1: Data_Unit.unit
        })
      };
      return () => {
        releaseReference.value = $value;
        return mark(report)("interrupted cleanup");
      };
    });
  };
}
function release(report) {
  return (label) => {
    return (releaseReference) => {
      const $action = report("releasing " + label);
      return () => {
        const $unit = $action();
        const stored = releaseReference.value;
        if (stored.tag === "Just") {
          const { _1: releaseEffect } = stored;
          return releaseEffect();
        }
        if (stored === "Nothing") {
          return report("missing release for " + label)();
        }
        throw $runtime.patternFailure();
      };
    };
  };
}
function registered(label) {
  return (releaseReference) => {
    return () => {
      const stored = releaseReference.value;
      if (stored.tag === "Just") {
        return [label];
      }
      if (stored === "Nothing") {
        return [];
      }
      throw $runtime.patternFailure();
    };
  };
}
function scopedScenario(report) {
  return (killParent) => {
    return (body) => {
      return () => {
        const childRelease = { value: "Nothing" };
        const grandchildRelease = { value: "Nothing" };
        const program = scoped(cleanupAwaitingRelease(report)(childRelease))(cleanupAwaitingRelease(report)(grandchildRelease))(body);
        const $action = Iris_Effect_Eff.run(program)(reportExit(report));
        const parent = $action();
        const $action$1 = /* @__PURE__ */ Data_Functor.void(Effect.functorEffect)(Iris_Effect_Eff.run(Iris_Effect_Eff.kill(parent))(reportExit(report)));
        if (killParent) {
          $action$1();
        }
        const $action$2 = registered("child")(childRelease);
        const childLabels = $action$2();
        const $action$3 = registered("grandchild")(grandchildRelease);
        const grandchildLabels = $action$3();
        const $action$4 = report("registered " + /* @__PURE__ */ Data_Show.show(/* @__PURE__ */ Data_Show.showArray(Data_Show.showString))([...childLabels, ...grandchildLabels]));
        const $unit = $action$4();
        const $action$5 = release(report)("child")(childRelease);
        const $unit$1 = $action$5();
        return release(report)("grandchild")(grandchildRelease)();
      };
    };
  };
}
export function scopedSucceeded(report) {
  return scopedScenario(report)(false)(mark(report)("body"));
}
export function scopedFailed(report) {
  return scopedScenario(report)(false)((environment) => ({
    tag: "Throw",
    _1: "error"
  }));
}
export function scopedDied(report) {
  const $function = scopedScenario(report)(false);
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
  return $function($result);
}
export function scopedCancelled(report) {
  return scopedScenario(report)(true)(pending(report));
}
