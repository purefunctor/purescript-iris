import * as Data_Function from "../Data.Function/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Ring from "../Data.Ring/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Ref from "../Effect.Ref/index.js";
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
    const modifyFunction = Data_Semiring.add(Data_Semiring.semiringInt)(step$1);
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
  const composeOuter = Data_Function.flip(Effect_Ref.modify)(counter);
  const composeInner = Data_Ring.sub(Data_Ring.ringInt);
  return (composeArgument) => composeOuter(composeInner(composeArgument));
}
export function useCallback(counter) {
  const composeOuter = Data_Function.flip(Effect_Ref.modify)(counter);
  const composeInner = (section274) => {
    return section274.step;
  };
  return (composeArgument) => composeOuter(composeInner(composeArgument));
}
export function step(value) {
  return /* @__PURE__ */ Math.imul(value, 3 | 0) + (1 | 0) | 0;
}
export function advance(counter) {
  return (items) => {
    const composeOuter = Data_Functor.void(Effect.functorEffect);
    const composeOuter$1 = Data_Function.flip(Effect_Ref.modify)(counter);
    const composeInner$1 = Data_Function.const(step);
    const composeInner = (composeArgument) => {
      return composeOuter$1(composeInner$1(composeArgument));
    };
    const $result = (composeArgument$1) => composeOuter(composeInner(composeArgument$1));
    const $length = items.length;
    const $actions = [];
    for (let $index = $length - 1; $index >= 0; $index--) {
      $actions.push($result(items[$index]));
    }
    return () => {
      for (let $index$1 = $length - 1; $index$1 >= 0; $index$1--) {
        $actions[$index$1]();
      }
      return Data_Unit.unit;
    };
  };
}
