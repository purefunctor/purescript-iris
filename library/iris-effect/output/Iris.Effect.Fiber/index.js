import * as Control_Category from "../Control.Category/index.js";
import * as Data_List from "../Data.List/index.js";
import * as Data_Map_Internal from "../Data.Map.Internal/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
import * as $foreign from "./foreign.js";
export const Pure = ($value0) => ({
  tag: "Pure",
  _1: $value0
});
export const Throw = ($value0) => ({
  tag: "Throw",
  _1: $value0
});
export const Cancel = "Cancel";
export const Supervise = ($value0) => ({
  tag: "Supervise",
  _1: $value0
});
export const Sync = ($value0) => ({
  tag: "Sync",
  _1: $value0
});
export const Fallible = ($value0) => ({
  tag: "Fallible",
  _1: $value0
});
export const Run = ($value0) => ({
  tag: "Run",
  _1: $value0
});
export const Async = ($value0) => ({
  tag: "Async",
  _1: $value0
});
export const Bind = ($value0) => ($value1) => ({
  tag: "Bind",
  _1: $value0,
  _2: $value1
});
export const Catch = ($value0) => ($value1) => ({
  tag: "Catch",
  _1: $value0,
  _2: $value1
});
export const Bracket = ($value0) => ($value1) => ($value2) => ({
  tag: "Bracket",
  _1: $value0,
  _2: $value1,
  _3: $value2
});
export const Fork = ($value0) => ($value1) => ({
  tag: "Fork",
  _1: $value0,
  _2: $value1
});
export const Succeeded = ($value0) => ({
  tag: "Succeeded",
  _1: $value0
});
export const Failed = ($value0) => ({
  tag: "Failed",
  _1: $value0
});
export const Cancelled = "Cancelled";
export const Died = ($value0) => ({
  tag: "Died",
  _1: $value0
});
const AttemptCatch = ($value0) => ({
  tag: "AttemptCatch",
  _1: $value0
});
const AttemptResume = ($value0) => ({
  tag: "AttemptResume",
  _1: $value0
});
const AttemptBracket = ($value0) => ($value1) => ({
  tag: "AttemptBracket",
  _1: $value0,
  _2: $value1
});
const AttemptRelease = ($value0) => ($value1) => ({
  tag: "AttemptRelease",
  _1: $value0,
  _2: $value1
});
const AttemptScope = ($value0) => ($value1) => ({
  tag: "AttemptScope",
  _1: $value0,
  _2: $value1
});
const AttemptFinalizer = ($value0) => ({
  tag: "AttemptFinalizer",
  _1: $value0
});
const AttemptFinalized = ($value0) => ({
  tag: "AttemptFinalized",
  _1: $value0
});
const Suspended = "Suspended";
const Running = "Running";
const Runnable = "Runnable";
const Registering = "Registering";
const Pending = ($value0) => ({
  tag: "Pending",
  _1: $value0
});
const Return = "Return";
const Completed = "Completed";
export function bindStep(step) {
  return (continuation) => {
    return {
      tag: "Bind",
      _1: step,
      _2: continuation
    };
  };
}
export function catchStep(step) {
  return (handler) => {
    return {
      tag: "Catch",
      _1: step,
      _2: handler
    };
  };
}
export function bracketStep(acquire) {
  return (conditions) => {
    return (use) => {
      return {
        tag: "Bracket",
        _1: acquire,
        _2: conditions,
        _3: use
      };
    };
  };
}
export function mapStep($function) {
  return (step) => {
    if (step.tag === "Pure") {
      const { _1: value } = step;
      return {
        tag: "Pure",
        _1: $function(value)
      };
    }
    return bindStep(step)((composeArgument) => ({
      tag: "Pure",
      _1: /* @__PURE__ */ $function(composeArgument)
    }));
  };
}
export function forkStep(child) {
  return (continuation) => {
    return {
      tag: "Fork",
      _1: child,
      _2: continuation
    };
  };
}
export function killStep(fiber) {
  return {
    tag: "Async",
    _1: (runtime) => {
      return (callback) => {
        const $action = interruptFiber(prioritize(runtime.scheduler))(fiber)(callback({
          tag: "Right",
          _1: Data_Unit.unit
        }));
        return () => {
          const cancel = $action();
          return {
            tag: "Sync",
            _1: cancel
          };
        };
      };
    }
  };
}
export function deferStep(thunk) {
  const $value = Data_Unit.unit;
  return {
    tag: "Run",
    _1: () => {
      let $value$1;
      $value$1 = $value;
      return thunk($value$1);
    }
  };
}
function tryEffect(effect) {
  const $argument = Data_Maybe.Just;
  return () => {
    return tryHost($argument, "Nothing", effect);
  };
}
function enqueue(scheduler) {
  return (thunk) => {
    const $reference = scheduler.back;
    return () => {
      const back = $reference.value;
      const $reference$1 = scheduler.back;
      const $value = {
        tag: "Cons",
        _1: thunk,
        _2: back
      };
      $reference$1.value = $value;
      return drainUnlessDraining(scheduler)();
    };
  };
}
function prioritize(scheduler) {
  return (thunk) => {
    const $reference = scheduler.front;
    return () => {
      const front = $reference.value;
      const $reference$1 = scheduler.front;
      const $value = {
        tag: "Cons",
        _1: thunk,
        _2: front
      };
      $reference$1.value = $value;
      return Data_Unit.unit;
    };
  };
}
function drainUnlessDraining(scheduler) {
  const $reference = scheduler.draining;
  return () => {
    const draining = $reference.value;
    const $condition = !draining;
    const $action = drain(scheduler);
    if ($condition) {
      $action();
    }
    return Data_Unit.unit;
  };
}
function drain(scheduler) {
  const $reference = scheduler.draining;
  return () => {
    $reference.value = true;
    const $reference$1 = scheduler.front;
    while (true) {
      let $condition;
      const front = $reference$1.value;
      $case: {
        if (front.tag === "Cons") {
          const { _1: thunk, _2: rest } = front;
          const $reference$2 = scheduler.front;
          $reference$2.value = rest;
          const $unit = thunk();
          $condition = false;
          break $case;
        }
        if (front === "Nil") {
          const $reference$3 = scheduler.back;
          const back = $reference$3.value;
          if (back === "Nil") {
            $condition = true;
            break $case;
          }
          const $reference$4 = scheduler.back;
          $reference$4.value = "Nil";
          const $reference$5 = scheduler.front;
          const $value = Data_List.reverse(back);
          $reference$5.value = $value;
          $condition = false;
          break $case;
        }
        throw new Error("Pattern match failure");
      }
      if ($condition) {
        break;
      }
    }
    const $reference$6 = scheduler.draining;
    $reference$6.value = false;
    return Data_Unit.unit;
  };
}
export function makeFiber(runtime) {
  return (step) => {
    return () => {
      const status = { value: "Suspended" };
      const runnableResult = { value: noResult };
      const exit = { value: noExit };
      const $value = opaqueStep(step);
      const current = { value: $value };
      const interrupt = { value: false };
      const observed = { value: false };
      const supervisor = { value: "Nothing" };
      const continuations = { value: "Nil" };
      const attempts = { value: "Nil" };
      const bracketCount = { value: 0 | 0 };
      const joins = { value: "Nil" };
      const joinIdentifier = { value: 0 | 0 };
      const runTick = { value: 0 | 0 };
      return {
        runtime,
        status,
        runnableResult,
        exit,
        current,
        interrupt,
        observed,
        supervisor,
        continuations,
        attempts,
        bracketCount,
        joins,
        joinIdentifier,
        runTick
      };
    };
  };
}
function schedule(fiber) {
  const $scrutinee = fiber.runtime;
  const runtime = $scrutinee;
  const $action = prioritize(runtime.scheduler)(run(fiber));
  return () => {
    const $unit = $action();
    return drainUnlessDraining(runtime.scheduler)();
  };
}
export function launchFiber(fiber) {
  return (onUncaught) => {
    const $action = onComplete(fiber)((section1508) => {
      if (section1508.tag === "Failed") {
        const { _1: error } = section1508;
        return onUncaught(error);
      }
      const $value = Data_Unit.unit;
      return () => {
        return $value;
      };
    });
    return () => {
      const $effect = $action();
      return schedule(fiber)();
    };
  };
}
export function joinFiber(fiber) {
  return (callback) => {
    return watchFiber(fiber)((consume) => {
      return () => {
        const bindValue = consume();
        return callback(bindValue)();
      };
    });
  };
}
export function watchFiber(fiber) {
  return (callback) => {
    const $action = onComplete(fiber)((exit) => {
      const $reference = fiber.observed;
      return callback(() => {
        $reference.value = true;
        return exit;
      });
    });
    return () => {
      const canceler = $action();
      const $reference$1 = fiber.status;
      const status = $reference$1.value;
      $case: {
        if (status === "Suspended") {
          schedule(fiber)();
          break $case;
        }
        break $case;
      }
      return canceler;
    };
  };
}
function interruptFiber(dispatch) {
  return (fiber) => {
    return (callback) => {
      const $action = onComplete(fiber)(($exit) => callback);
      return () => {
        const canceler = $action();
        const $action$1 = requestCancel(dispatch)(fiber);
        const $unit = $action$1();
        return canceler;
      };
    };
  };
}
function requestCancel(dispatch) {
  return (fiber) => {
    const $reference = fiber.status;
    return () => {
      const status = $reference.value;
      if (status === "Completed") {
        return Data_Unit.unit;
      }
      const $reference$1 = fiber.interrupt;
      $reference$1.value = true;
      const $reference$2 = fiber.bracketCount;
      const bracketCount = $reference$2.value;
      const $reference$3 = fiber.status;
      const abandon = () => {
        $reference$3.value = "Return";
        const $reference$4 = fiber.exit;
        $reference$4.value = "Cancelled";
        return Data_Unit.unit;
      };
      const abandonRegistration = () => {
        const $unit = abandon();
        const $reference$5 = fiber.runTick;
        const runTick = $reference$5.value;
        const $reference$6 = fiber.runTick;
        const $value = runTick + (1 | 0) | 0;
        $reference$6.value = $value;
        return Data_Unit.unit;
      };
      const $condition = bracketCount === (0 | 0);
      let $result;
      $case: {
        if (status === "Suspended") {
          $result = () => {
            const $unit$1 = abandon();
            return dispatch(schedule(fiber))();
          };
          break $case;
        }
        if (status === "Registering") {
          $result = abandonRegistration;
          break $case;
        }
        if (status.tag === "Pending") {
          const { _1: pending } = status;
          $result = () => {
            const $unit$2 = abandonRegistration();
            const $action = pushAttempt(fiber)({
              tag: "AttemptFinalizer",
              _1: opaqueStep(pending)
            });
            const $unit$3 = $action();
            return dispatch(schedule(fiber))();
          };
          break $case;
        }
        if (status === "Runnable") {
          $result = abandon;
          break $case;
        }
        const $value$1 = Data_Unit.unit;
        $result = () => {
          return $value$1;
        };
        break $case;
      }
      if ($condition) {
        $result();
      }
      return Data_Unit.unit;
    };
  };
}
function notify(join) {
  return (exit) => {
    const $value = Data_Unit.unit;
    const $action = tryEffect(() => {
      return join(exit)();
    });
    return () => {
      const escaped = $action();
      if (escaped.tag === "Just") {
        const { _1: error } = escaped;
        return nextTurn(Effect_Exception.throwException(error))();
      }
      if (escaped === "Nothing") {
        return Data_Unit.unit;
      }
      throw new Error("Pattern match failure");
    };
  };
}
function onComplete(fiber) {
  return (join) => {
    const $reference = fiber.status;
    return () => {
      const status = $reference.value;
      if (status === "Completed") {
        const $reference$1 = fiber.exit;
        const exit = $reference$1.value;
        const $action = notify(join)(exit);
        const $unit = $action();
        const $value = Data_Unit.unit;
        return () => {
          return $value;
        };
      }
      const $reference$2 = fiber.joinIdentifier;
      const identifier = $reference$2.value;
      const $reference$3 = fiber.joinIdentifier;
      const $value$1 = identifier + (1 | 0) | 0;
      $reference$3.value = $value$1;
      const $reference$4 = fiber.joins;
      const joins = $reference$4.value;
      const $reference$5 = fiber.joins;
      const $value$2 = {
        tag: "Cons",
        _1: {
          identifier,
          join
        },
        _2: joins
      };
      $reference$5.value = $value$2;
      const $reference$6 = fiber.joins;
      return () => {
        const remaining = $reference$6.value;
        const $reference$7 = fiber.joins;
        const $value$3 = Data_List.filter((entry) => entry.identifier !== identifier)(remaining);
        $reference$7.value = $value$3;
        return Data_Unit.unit;
      };
    };
  };
}
function pushAttempt(fiber) {
  return (attempt) => {
    const $reference = fiber.attempts;
    return () => {
      const attempts = $reference.value;
      const $reference$1 = fiber.attempts;
      const $value = {
        tag: "Cons",
        _1: attempt,
        _2: attempts
      };
      $reference$1.value = $value;
      return Data_Unit.unit;
    };
  };
}
function enterFinalizer(fiber) {
  const $reference = fiber.exit;
  return () => {
    const exit = $reference.value;
    const $action = pushAttempt(fiber)({
      tag: "AttemptFinalized",
      _1: exit
    });
    const $unit = $action();
    const $reference$1 = fiber.bracketCount;
    const bracketCount = $reference$1.value;
    const $reference$2 = fiber.bracketCount;
    const $value = bracketCount + (1 | 0) | 0;
    $reference$2.value = $value;
    return Data_Unit.unit;
  };
}
function die(fiber) {
  return (error) => {
    const $reference = fiber.exit;
    const $value = {
      tag: "Died",
      _1: error
    };
    return () => {
      $reference.value = $value;
      const $reference$1 = fiber.status;
      $reference$1.value = "Return";
      return Data_Unit.unit;
    };
  };
}
function suspendContinuations(fiber) {
  const $reference = fiber.continuations;
  return () => {
    const continuations = $reference.value;
    $case: {
      if (continuations === "Nil") {
        break $case;
      }
      pushAttempt(fiber)({
        tag: "AttemptResume",
        _1: continuations
      })();
      break $case;
    }
    const $reference$1 = fiber.continuations;
    $reference$1.value = "Nil";
    return Data_Unit.unit;
  };
}
function run(fiber) {
  const $reference = fiber.status;
  return () => {
    const initial = $reference.value;
    const $action = tryEffect(runFromStatus(fiber));
    while (true) {
      let $condition;
      const escaped = $action();
      $case: {
        if (escaped.tag === "Just") {
          const { _1: defect } = escaped;
          const $action$1 = die(fiber)(defect);
          const $unit = $action$1();
          const $reference$1 = fiber.runTick;
          const runTick = $reference$1.value;
          const $reference$2 = fiber.runTick;
          const $value = runTick + (1 | 0) | 0;
          $reference$2.value = $value;
          $condition = false;
          break $case;
        }
        if (escaped === "Nothing") {
          $condition = true;
          break $case;
        }
        throw new Error("Pattern match failure");
      }
      if ($condition) {
        break;
      }
    }
    const $reference$3 = fiber.status;
    const status = $reference$3.value;
    if (initial === "Completed") {
      return Data_Unit.unit;
    }
    if (status === "Completed") {
      const $reference$4 = fiber.exit;
      const exit = $reference$4.value;
      return complete(fiber)(exit)();
    }
    return Data_Unit.unit;
  };
}
function runFromStatus(fiber) {
  const $reference = fiber.status;
  return () => {
    const status = $reference.value;
    if (status === "Suspended") {
      const $reference$1 = fiber.status;
      $reference$1.value = "Running";
      return runSteps(fiber)();
    }
    if (status === "Runnable") {
      const $reference$2 = fiber.status;
      $reference$2.value = "Running";
      const $reference$3 = fiber.runnableResult;
      const result = $reference$3.value;
      const $reference$4 = fiber.runnableResult;
      $reference$4.value = noResult;
      const $action = deliver(fiber)(result);
      const stop = $action();
      const $condition = !stop;
      const $action$1 = runSteps(fiber);
      if ($condition) {
        $action$1();
      }
      return Data_Unit.unit;
    }
    if (status === "Return") {
      const $reference$5 = fiber.status;
      $reference$5.value = "Running";
      const $action$2 = returnStep(fiber);
      const stop$1 = $action$2();
      const $condition$1 = !stop$1;
      const $action$3 = runSteps(fiber);
      if ($condition$1) {
        $action$3();
      }
      return Data_Unit.unit;
    }
    if (status === "Running") {
      return Data_Unit.unit;
    }
    if (status === "Registering") {
      return Data_Unit.unit;
    }
    if (status.tag === "Pending") {
      return Data_Unit.unit;
    }
    if (status === "Completed") {
      return Data_Unit.unit;
    }
    throw new Error("Pattern match failure");
  };
}
function deliver(fiber) {
  return (result) => {
    if (result.tag === "Left") {
      const { _1: error } = result;
      return failWith(fiber)(error);
    }
    if (result.tag === "Right") {
      const { _1: value } = result;
      return succeedWith(fiber)(value);
    }
    throw new Error("Pattern match failure");
  };
}
function succeedWith(fiber) {
  return (value) => {
    const $reference = fiber.continuations;
    return () => {
      const continuations = $reference.value;
      if (continuations.tag === "Cons") {
        const { _1: continuation, _2: rest } = continuations;
        const $reference$1 = fiber.continuations;
        $reference$1.value = rest;
        const $reference$2 = fiber.current;
        const $value = continuation(value);
        $reference$2.value = $value;
        return false;
      }
      if (continuations === "Nil") {
        const $reference$3 = fiber.exit;
        const $value$1 = {
          tag: "Succeeded",
          _1: value
        };
        $reference$3.value = $value$1;
        return returnStep(fiber)();
      }
      throw new Error("Pattern match failure");
    };
  };
}
function failWith(fiber) {
  return (error) => {
    const $reference = fiber.exit;
    const $value = {
      tag: "Failed",
      _1: error
    };
    return () => {
      $reference.value = $value;
      return returnStep(fiber)();
    };
  };
}
function continueWith(fiber) {
  return (step) => {
    const $reference = fiber.current;
    return () => {
      $reference.value = step;
      return false;
    };
  };
}
function pushContinuation(fiber) {
  return (continuation) => {
    const $reference = fiber.continuations;
    return () => {
      const continuations = $reference.value;
      const $reference$1 = fiber.continuations;
      const $value = {
        tag: "Cons",
        _1: continuation,
        _2: continuations
      };
      $reference$1.value = $value;
      return Data_Unit.unit;
    };
  };
}
function runSteps(fiber) {
  const $reference = fiber.current;
  return () => {
    while (true) {
      let $condition;
      const step = $reference.value;
      $case: {
        if (step.tag === "Bind") {
          const { _1: inner, _2: continuation } = step;
          if (inner.tag === "Pure") {
            const { _1: value } = inner;
            $condition = continueWith(fiber)(continuation(value))();
            break $case;
          }
          if (inner.tag === "Sync") {
            const { _1: effect } = inner;
            const value$1 = effect();
            $condition = continueWith(fiber)(continuation(value$1))();
            break $case;
          }
          if (inner.tag === "Fallible") {
            const { _1: effect$1 } = inner;
            const result = effect$1();
            if (result.tag === "Left") {
              const { _1: error } = result;
              $condition = failWith(fiber)(error)();
              break $case;
            }
            if (result.tag === "Right") {
              const { _1: value$2 } = result;
              $condition = continueWith(fiber)(continuation(value$2))();
              break $case;
            }
            throw new Error("Pattern match failure");
          }
          if (inner.tag === "Throw") {
            const { _1: error$1 } = inner;
            $condition = failWith(fiber)(error$1)();
            break $case;
          }
          if (inner.tag === "Run") {
            const { _1: effect$2 } = inner;
            const next = effect$2();
            if (next.tag === "Pure") {
              const { _1: value$3 } = next;
              $condition = continueWith(fiber)(continuation(value$3))();
              break $case;
            }
            if (next.tag === "Sync") {
              const { _1: nextEffect } = next;
              const value$4 = nextEffect();
              $condition = continueWith(fiber)(continuation(value$4))();
              break $case;
            }
            if (next.tag === "Fallible") {
              const { _1: nextEffect$1 } = next;
              const result$1 = nextEffect$1();
              if (result$1.tag === "Left") {
                const { _1: error$2 } = result$1;
                $condition = failWith(fiber)(error$2)();
                break $case;
              }
              if (result$1.tag === "Right") {
                const { _1: value$5 } = result$1;
                $condition = continueWith(fiber)(continuation(value$5))();
                break $case;
              }
              throw new Error("Pattern match failure");
            }
            if (next.tag === "Throw") {
              const { _1: error$3 } = next;
              $condition = failWith(fiber)(error$3)();
              break $case;
            }
            const $action = pushContinuation(fiber)(continuation);
            const $unit = $action();
            $condition = continueWith(fiber)(next)();
            break $case;
          }
          const $action$1 = pushContinuation(fiber)(continuation);
          const $unit$1 = $action$1();
          $condition = continueWith(fiber)(inner)();
          break $case;
        }
        if (step.tag === "Pure") {
          const { _1: value$6 } = step;
          $condition = succeedWith(fiber)(value$6)();
          break $case;
        }
        if (step.tag === "Sync") {
          const { _1: effect$3 } = step;
          const value$7 = effect$3();
          $condition = succeedWith(fiber)(value$7)();
          break $case;
        }
        if (step.tag === "Fallible") {
          const { _1: effect$4 } = step;
          const result$2 = effect$4();
          if (result$2.tag === "Left") {
            const { _1: error$4 } = result$2;
            $condition = failWith(fiber)(error$4)();
            break $case;
          }
          if (result$2.tag === "Right") {
            const { _1: value$8 } = result$2;
            $condition = succeedWith(fiber)(value$8)();
            break $case;
          }
          throw new Error("Pattern match failure");
        }
        if (step.tag === "Throw") {
          const { _1: error$5 } = step;
          $condition = failWith(fiber)(error$5)();
          break $case;
        }
        if (step === "Cancel") {
          const $reference$1 = fiber.exit;
          $reference$1.value = "Cancelled";
          $condition = returnStep(fiber)();
          break $case;
        }
        if (step.tag === "Run") {
          const { _1: effect$5 } = step;
          const next$1 = effect$5();
          $condition = continueWith(fiber)(next$1)();
          break $case;
        }
        if (step.tag === "Async") {
          const { _1: register } = step;
          const $reference$2 = fiber.runTick;
          const localRunTick = $reference$2.value;
          const $reference$3 = fiber.status;
          $reference$3.value = "Registering";
          const $scrutinee = fiber.runtime;
          const runtime = $scrutinee;
          const $action$2 = register(fiber.runtime)((result$3) => {
            const $reference$4 = fiber.runTick;
            return () => {
              const tick = $reference$4.value;
              const $condition$1 = tick === localRunTick;
              const $reference$5 = fiber.runTick;
              const $value = tick + (1 | 0) | 0;
              if ($condition$1) {
                $reference$5.value = $value;
                const $function = enqueue(runtime.scheduler);
                const $reference$6 = fiber.runTick;
                $function(() => {
                  const resumeTick = $reference$6.value;
                  const $condition$2 = resumeTick === (localRunTick + (1 | 0) | 0);
                  const $reference$7 = fiber.runnableResult;
                  if ($condition$2) {
                    $reference$7.value = result$3;
                    const $reference$8 = fiber.status;
                    $reference$8.value = "Runnable";
                    run(fiber)();
                  }
                  return Data_Unit.unit;
                })();
              }
              return Data_Unit.unit;
            };
          });
          const canceler = $action$2();
          const $reference$9 = fiber.status;
          const status = $reference$9.value;
          const $reference$10 = fiber.runTick;
          const tick$1 = $reference$10.value;
          const $reference$11 = fiber.interrupt;
          const interrupt = $reference$11.value;
          const $reference$12 = fiber.bracketCount;
          const bracketCount = $reference$12.value;
          let $result;
          $case$1: {
            if (status === "Return") {
              $result = true;
              break $case$1;
            }
            $result = interrupt && bracketCount === (0 | 0) && tick$1 === localRunTick;
            break $case$1;
          }
          const cancelled = $result;
          if (cancelled) {
            const $reference$13 = fiber.runTick;
            const $value$1 = tick$1 + (1 | 0) | 0;
            $reference$13.value = $value$1;
            const $reference$14 = fiber.exit;
            $reference$14.value = "Cancelled";
            const $action$3 = pushAttempt(fiber)({
              tag: "AttemptFinalizer",
              _1: opaqueStep(canceler)
            });
            const $unit$2 = $action$3();
            const $reference$15 = fiber.status;
            $reference$15.value = "Running";
            $condition = returnStep(fiber)();
            break $case;
          } else {
            const $reference$16 = fiber.status;
            const $value$2 = {
              tag: "Pending",
              _1: canceler
            };
            $reference$16.value = $value$2;
            $condition = true;
            break $case;
          }
        }
        if (step.tag === "Catch") {
          const { _1: inner$1, _2: handler } = step;
          const $action$4 = suspendContinuations(fiber);
          const $unit$3 = $action$4();
          const $action$5 = pushAttempt(fiber)({
            tag: "AttemptCatch",
            _1: handler
          });
          const $unit$4 = $action$5();
          $condition = continueWith(fiber)(opaqueStep(inner$1))();
          break $case;
        }
        if (step.tag === "Bracket") {
          const { _1: acquire, _2: conditions, _3: use } = step;
          const $reference$17 = fiber.bracketCount;
          const bracketCount$1 = $reference$17.value;
          const $reference$18 = fiber.bracketCount;
          const $value$3 = bracketCount$1 + (1 | 0) | 0;
          $reference$18.value = $value$3;
          const $action$6 = suspendContinuations(fiber);
          const $unit$5 = $action$6();
          const $action$7 = pushAttempt(fiber)({
            tag: "AttemptBracket",
            _1: conditions,
            _2: use
          });
          const $unit$6 = $action$7();
          $condition = continueWith(fiber)(acquire)();
          break $case;
        }
        if (step.tag === "Supervise") {
          const { _1: program } = step;
          const $reference$19 = fiber.supervisor;
          const previous = $reference$19.value;
          const $value$4 = Data_Map_Internal.empty;
          const children = { value: $value$4 };
          const next$2 = { value: 0 | 0 };
          const closing = { value: "Nothing" };
          const supervisor = {
            children,
            next: next$2,
            closing
          };
          const $action$8 = suspendContinuations(fiber);
          const $unit$7 = $action$8();
          const $action$9 = pushAttempt(fiber)({
            tag: "AttemptScope",
            _1: supervisor,
            _2: previous
          });
          const $unit$8 = $action$9();
          const $reference$20 = fiber.supervisor;
          const $value$5 = {
            tag: "Just",
            _1: supervisor
          };
          $reference$20.value = $value$5;
          $condition = continueWith(fiber)(program)();
          break $case;
        }
        if (step.tag === "Fork") {
          const { _1: child, _2: continuation$1 } = step;
          const $action$10 = makeFiber(fiber.runtime)(child);
          const forked = $action$10();
          const $reference$21 = fiber.supervisor;
          const supervisor$1 = $reference$21.value;
          const $scrutinee$1 = fiber.runtime;
          const runtime$1 = $scrutinee$1;
          const $reference$22 = fiber.runnableResult;
          const $value$6 = {
            tag: "Right",
            _1: continuation$1(forked)
          };
          $reference$22.value = $value$6;
          const $reference$23 = fiber.status;
          $reference$23.value = "Runnable";
          const $action$11 = prioritize(runtime$1.scheduler)(run(fiber));
          const $unit$9 = $action$11();
          $case$2: {
            if (supervisor$1 === "Nothing") {
              schedule(forked)();
              break $case$2;
            }
            if (supervisor$1.tag === "Just") {
              const { _1: scope } = supervisor$1;
              startSupervised(scope)(forked)();
              break $case$2;
            }
            throw new Error("Pattern match failure");
          }
          $condition = true;
          break $case;
        }
        throw new Error("Pattern match failure");
      }
      if ($condition) {
        break;
      }
    }
    return Data_Unit.unit;
  };
}
function startSupervised(scope) {
  return (child) => {
    const $reference = scope.closing;
    return () => {
      const closing = $reference.value;
      if (closing.tag === "Just") {
        return requestCancel(categoryFunctionDictIdentity)(child)();
      }
      if (closing === "Nothing") {
        const $reference$1 = scope.next;
        const identifier = $reference$1.value;
        const $reference$2 = scope.next;
        const $value = identifier + (1 | 0) | 0;
        $reference$2.value = $value;
        const $reference$3 = child.supervisor;
        const $value$1 = {
          tag: "Just",
          _1: scope
        };
        $reference$3.value = $value$1;
        const modifyFunction = /* @__PURE__ */ Data_Map_Internal.insert(Data_Ord.ordInt)(identifier)(requestCancel(categoryFunctionDictIdentity)(child));
        const modifyReference = scope.children;
        const $result = () => {
          const value = modifyReference.value;
          const $value$2 = modifyFunction(value);
          modifyReference.value = $value$2;
          return Data_Unit.unit;
        };
        const $unit = $result();
        const $action = onComplete(child)(($exit) => {
          const modifyFunction$1 = /* @__PURE__ */ Data_Map_Internal.delete(Data_Ord.ordInt)(identifier);
          const modifyReference$1 = scope.children;
          const $result$1 = () => {
            const value$1 = modifyReference$1.value;
            const $value$3 = modifyFunction$1(value$1);
            return modifyReference$1.value = $value$3;
          };
          return () => {
            const remaining = $result$1();
            const $condition = Data_Map_Internal.isEmpty(remaining);
            const $reference$4 = scope.closing;
            if ($condition) {
              const waiting = $reference$4.value;
              $case: {
                if (waiting.tag === "Just") {
                  const { _1: done } = waiting;
                  done();
                  break $case;
                }
                if (waiting === "Nothing") {
                  break $case;
                }
                throw new Error("Pattern match failure");
              }
            }
            return Data_Unit.unit;
          };
        });
        const $effect = $action();
        return schedule(child)();
      }
      throw new Error("Pattern match failure");
    };
  };
}
function closeScope(scope) {
  return (children) => {
    return {
      tag: "Async",
      _1: ($runtime) => {
        return (callback) => {
          const $reference = scope.closing;
          const $value = {
            tag: "Just",
            _1: callback({
              tag: "Right",
              _1: Data_Unit.unit
            })
          };
          return () => {
            $reference.value = $value;
            const $value$1 = Data_Map_Internal.values(children);
            let pending = $value$1;
            while (true) {
              let $condition;
              const rest = pending;
              $case: {
                if (rest === "Nil") {
                  $condition = true;
                  break $case;
                }
                if (rest.tag === "Cons") {
                  const { _1: cancel, _2: more } = rest;
                  pending = more;
                  const $unit = cancel();
                  $condition = false;
                  break $case;
                }
                throw new Error("Pattern match failure");
              }
              if ($condition) {
                break;
              }
            }
            return {
              tag: "Pure",
              _1: Data_Unit.unit
            };
          };
        };
      }
    };
  };
}
function returnStep(fiber) {
  const $reference = fiber.continuations;
  return () => {
    $reference.value = "Nil";
    const $reference$1 = fiber.attempts;
    while (true) {
      let $condition;
      const attempts = $reference$1.value;
      const $reference$2 = fiber.interrupt;
      const interrupt = $reference$2.value;
      const $reference$3 = fiber.bracketCount;
      const bracketCount = $reference$3.value;
      const $reference$4 = fiber.exit;
      const outcome = $reference$4.value;
      let $result;
      $case: {
        if (outcome.tag === "Died") {
          $result = outcome;
          break $case;
        }
        {
          if (interrupt && bracketCount === (0 | 0)) {
            $result = "Cancelled";
            break $case;
          }
        }
        $result = outcome;
        break $case;
      }
      const exit = $result;
      const $reference$5 = fiber.exit;
      $reference$5.value = exit;
      $case$1: {
        if (attempts === "Nil") {
          const $reference$6 = fiber.current;
          $reference$6.value = noStep;
          const $reference$7 = fiber.supervisor;
          $reference$7.value = "Nothing";
          const $reference$8 = fiber.status;
          $reference$8.value = "Completed";
          $condition = true;
          break $case$1;
        }
        if (attempts.tag === "Cons") {
          const { _1: attempt, _2: rest } = attempts;
          const $reference$9 = fiber.attempts;
          $reference$9.value = rest;
          if (attempt.tag === "AttemptCatch") {
            const { _1: handler } = attempt;
            if (exit.tag === "Failed") {
              const { _1: error } = exit;
              const $reference$10 = fiber.current;
              const $value = handler(error);
              $reference$10.value = $value;
              $condition = true;
              break $case$1;
            }
            $condition = false;
            break $case$1;
          }
          if (attempt.tag === "AttemptResume") {
            const { _1: continuations } = attempt;
            if (exit.tag === "Succeeded" && continuations.tag === "Cons") {
              const { _1: value } = exit;
              const { _1: continuation, _2: others } = continuations;
              const $reference$11 = fiber.continuations;
              $reference$11.value = others;
              const $reference$12 = fiber.current;
              const $value$1 = continuation(value);
              $reference$12.value = $value$1;
              $condition = true;
              break $case$1;
            }
            $condition = false;
            break $case$1;
          }
          if (attempt.tag === "AttemptBracket") {
            const { _1: conditions, _2: use } = attempt;
            const $reference$13 = fiber.bracketCount;
            const $value$2 = bracketCount - (1 | 0) | 0;
            $reference$13.value = $value$2;
            if (exit.tag === "Succeeded") {
              const { _1: resource } = exit;
              const $action = pushAttempt(fiber)({
                tag: "AttemptRelease",
                _1: conditions,
                _2: resource
              });
              const $unit = $action();
              if (interrupt && bracketCount === (1 | 0)) {
                $condition = false;
                break $case$1;
              } else {
                const $reference$14 = fiber.current;
                const $value$3 = use(resource);
                $reference$14.value = $value$3;
                $condition = true;
                break $case$1;
              }
            }
            $condition = false;
            break $case$1;
          }
          if (attempt.tag === "AttemptRelease") {
            const { _1: conditions$1, _2: resource$1 } = attempt;
            const $action$1 = enterFinalizer(fiber);
            const $unit$1 = $action$1();
            let $result$1;
            $case$2: {
              if (exit === "Cancelled") {
                $result$1 = conditions$1.killed(resource$1);
                break $case$2;
              }
              if (exit.tag === "Died") {
                const { _1: error$1 } = exit;
                $result$1 = conditions$1.died(error$1)(resource$1);
                break $case$2;
              }
              if (exit.tag === "Failed") {
                const { _1: error$2 } = exit;
                $result$1 = conditions$1.failed(error$2)(resource$1);
                break $case$2;
              }
              if (exit.tag === "Succeeded") {
                const { _1: value$1 } = exit;
                $result$1 = conditions$1.completed(value$1)(resource$1);
                break $case$2;
              }
              throw new Error("Pattern match failure");
            }
            const finalizer = $result$1;
            const $reference$15 = fiber.current;
            const $value$4 = opaqueStep(finalizer);
            $reference$15.value = $value$4;
            $condition = true;
            break $case$1;
          }
          if (attempt.tag === "AttemptScope") {
            const { _1: scope, _2: previous } = attempt;
            const $reference$16 = fiber.supervisor;
            $reference$16.value = previous;
            const $reference$17 = scope.children;
            const children = $reference$17.value;
            if (Data_Map_Internal.isEmpty(children)) {
              $condition = false;
              break $case$1;
            } else {
              const $action$2 = enterFinalizer(fiber);
              const $unit$2 = $action$2();
              const $reference$18 = fiber.current;
              const $value$5 = opaqueStep(closeScope(scope)(children));
              $reference$18.value = $value$5;
              $condition = true;
              break $case$1;
            }
          }
          if (attempt.tag === "AttemptFinalizer") {
            const { _1: finalizer$1 } = attempt;
            const $action$3 = enterFinalizer(fiber);
            const $unit$3 = $action$3();
            const $reference$19 = fiber.current;
            $reference$19.value = finalizer$1;
            $condition = true;
            break $case$1;
          }
          if (attempt.tag === "AttemptFinalized") {
            const { _1: saved } = attempt;
            const $reference$20 = fiber.bracketCount;
            const $value$6 = bracketCount - (1 | 0) | 0;
            $reference$20.value = $value$6;
            let $result$2;
            $case$3: {
              if (saved.tag === "Died") {
                $result$2 = saved;
                break $case$3;
              }
              if (exit.tag === "Died") {
                $result$2 = exit;
                break $case$3;
              }
              if (exit === "Cancelled") {
                $result$2 = "Cancelled";
                break $case$3;
              }
              if (saved.tag === "Succeeded" && exit.tag === "Failed") {
                $result$2 = exit;
                break $case$3;
              }
              $result$2 = saved;
              break $case$3;
            }
            const result = $result$2;
            const $reference$21 = fiber.exit;
            $reference$21.value = result;
            $condition = false;
            break $case$1;
          }
          throw new Error("Pattern match failure");
        }
        throw new Error("Pattern match failure");
      }
      if ($condition) {
        break;
      }
    }
    const $reference$22 = fiber.status;
    const status = $reference$22.value;
    if (status === "Completed") {
      return true;
    }
    return false;
  };
}
function complete(fiber) {
  return (exit) => {
    const $reference = fiber.joins;
    return () => {
      const joins = $reference.value;
      const $reference$1 = fiber.joins;
      $reference$1.value = "Nil";
      const $value = Data_List.reverse(joins);
      let remaining = $value;
      while (true) {
        let $condition;
        const pending = remaining;
        $case: {
          if (pending.tag === "Cons") {
            const { _1: entry, _2: rest } = pending;
            remaining = rest;
            const $action = notify(entry.join)(exit);
            const $unit = $action();
            $condition = false;
            break $case;
          }
          if (pending === "Nil") {
            $condition = true;
            break $case;
          }
          throw new Error("Pattern match failure");
        }
        if ($condition) {
          break;
        }
      }
      if (exit.tag === "Died") {
        const { _1: error } = exit;
        const $reference$2 = fiber.observed;
        const observed = $reference$2.value;
        const $condition$1 = !observed;
        const $reference$3 = fiber.observed;
        const $action$2 = nextTurn(() => {
          const claimed = $reference$3.value;
          const $condition$2 = !claimed;
          const $action$1 = Effect_Exception.throwException(error);
          if ($condition$2) {
            $action$1();
          }
          return Data_Unit.unit;
        });
        if ($condition$1) {
          $action$2();
        }
        return Data_Unit.unit;
      }
      return Data_Unit.unit;
    };
  };
}
const tryHost = $foreign["tryHost"];
const nextTurn = $foreign["nextTurn"];
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
const toOpaque = Unsafe_Coerce.unsafeCoerce;
const opaqueStep = Unsafe_Coerce.unsafeCoerce;
const noResult = {
  tag: "Right",
  _1: toOpaque(Data_Unit.unit)
};
const noStep = {
  tag: "Pure",
  _1: toOpaque(Data_Unit.unit)
};
const noExit = {
  tag: "Succeeded",
  _1: toOpaque(Data_Unit.unit)
};
export const newRuntime = /* @__PURE__ */ (() => {
  return () => {
    const front = { value: "Nil" };
    const back = { value: "Nil" };
    const draining = { value: false };
    return { scheduler: {
      front,
      back,
      draining
    } };
  };
})();
export const killFiber = interruptFiber(categoryFunctionDictIdentity);
