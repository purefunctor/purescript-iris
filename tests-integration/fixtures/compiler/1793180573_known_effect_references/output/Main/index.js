import "../Data.Function/index.js";
import "../Data.Functor/index.js";
import "../Data.Ring/index.js";
import "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import "../Effect/index.js";
import "../Effect.Ref/index.js";
export function newCounter(value) {
  return () => {
    return { value };
  };
}
export function readCounter(counter) {
  return () => {
    return counter.value;
  };
}
export function resetCounter(counter) {
  return () => {
    counter.value = 0 | 0;
    return Data_Unit.unit;
  };
}
export function incrementCounter(counter) {
  return () => {
    const section103 = counter.value;
    const $value = section103 + (1 | 0) | 0;
    return counter.value = $value;
  };
}
export function addToField(step$1) {
  return (state) => {
    const modifyFunction = (right) => {
      return step$1 + right | 0;
    };
    const modifyReference = state.counter;
    return () => {
      const value = modifyReference.value;
      const $value = modifyFunction(value);
      return modifyReference.value = $value;
    };
  };
}
export function countTwice(value) {
  return () => {
    let counter = value;
    const section168 = counter;
    const $value = /* @__PURE__ */ Math.imul(section168, 2 | 0);
    counter = $value;
    const $value$1 = value + (1 | 0) | 0;
    counter = $value$1;
    let next;
    const section195 = counter;
    const $value$2 = /* @__PURE__ */ Math.imul(section195, 10 | 0);
    next = counter = $value$2;
    const current = counter;
    return next + current | 0;
  };
}
export function remaining(counter) {
  return (composeArgument) => {
    return () => {
      const value = counter.value;
      const $value = composeArgument - value | 0;
      return counter.value = $value;
    };
  };
}
export function useCallback(counter) {
  return (composeArgument) => {
    const a = composeArgument.step;
    return () => {
      const value = counter.value;
      const $value = a(value);
      return counter.value = $value;
    };
  };
}
export function step(value) {
  return /* @__PURE__ */ Math.imul(value, 3 | 0) + (1 | 0) | 0;
}
export function advance(counter) {
  return (items) => {
    const $length = items.length;
    const $actions = [];
    for (let $index = $length - 1; $index >= 0; $index--) {
      const composeArgument = items[$index];
      $actions.push(() => {
        const value = counter.value;
        const $value = /* @__PURE__ */ Math.imul(value, 3 | 0) + (1 | 0) | 0;
        counter.value = $value;
        return Data_Unit.unit;
      });
    }
    return () => {
      for (let $index$1 = $length - 1; $index$1 >= 0; $index$1--) {
        $actions[$index$1]();
      }
      return Data_Unit.unit;
    };
  };
}
