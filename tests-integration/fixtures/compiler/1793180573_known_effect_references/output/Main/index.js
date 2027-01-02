import * as Data_Function from "../Data.Function/index.js";
import "../Data.Ring/index.js";
import "../Data.Semiring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect_Ref from "../Effect.Ref/index.js";
import { modifyImpl as Effect_Ref_modifyImpl } from "../Effect.Ref/foreign.js";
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
    const section98 = counter.value;
    const $value = section98 + (1 | 0) | 0;
    return counter.value = $value;
  };
}
export function addToField(step) {
  return (state) => {
    const modifyFunction = (right) => {
      return step + right | 0;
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
    const section163 = counter;
    const $value = /* @__PURE__ */ Math.imul(section163, 2 | 0);
    counter = $value;
    const $value$1 = value + (1 | 0) | 0;
    counter = $value$1;
    let next;
    const section190 = counter;
    const $value$2 = /* @__PURE__ */ Math.imul(section190, 10 | 0);
    next = counter = $value$2;
    const current = counter;
    return next + current | 0;
  };
}
export function remaining(counter) {
  return (composeArgument) => {
    return Effect_Ref_modifyImpl((s) => {
      const s_ = composeArgument - s | 0;
      return {
        state: s_,
        value: s_
      };
    })(counter);
  };
}
export function useCallback(counter) {
  const composeOuter = Data_Function.flip(Effect_Ref.modify)(counter);
  return (composeArgument) => composeOuter(composeArgument.step);
}
