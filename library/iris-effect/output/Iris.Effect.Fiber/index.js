import * as Data_Unit from "../Data.Unit/index.js";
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
    return {
      tag: "Bind",
      _1: step,
      _2: (composeArgument) => ({
        tag: "Pure",
        _1: /* @__PURE__ */ $function(composeArgument)
      })
    };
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
export const newRuntime = $foreign["newRuntime"];
export const makeFiber = $foreign["makeFiber"];
export const launchFiber = $foreign["launchFiber"];
export const watchFiber = $foreign["watchFiber"];
export const killFiber = $foreign["killFiber"];
export const killStep = $foreign["killStep"];
