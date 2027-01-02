import * as $runtime from "../runtime.js";
import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Function from "../Data.Function/index.js";
import * as Data_Ring from "../Data.Ring/index.js";
import * as Data_Semiring from "../Data.Semiring/index.js";
import "../Data.Unit/index.js";
export const Cursor = ($value0) => ($value1) => ({
  tag: "Cursor",
  _1: $value0,
  _2: $value1
});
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
    return counter.value = 0 | 0;
  };
}
export function incrementCounter(counter) {
  return () => {
    const section120 = counter.value;
    const $value = section120 + (1 | 0) | 0;
    return counter.value = $value;
  };
}
export function countTwice(value) {
  let counter = value;
  const section156 = counter;
  const $value = /* @__PURE__ */ Math.imul(section156, 2 | 0);
  counter = $value;
  const $value$1 = value + (1 | 0) | 0;
  const written = counter = $value$1;
  let next;
  const section184 = counter;
  const $value$2 = /* @__PURE__ */ Math.imul(section184, 10 | 0);
  next = counter = $value$2;
  const current = counter;
  return (written + next | 0) + current | 0;
}
export function swapCounter(value) {
  let counter = value;
  let previous;
  const old = counter;
  const modified = {
    state: old + (1 | 0) | 0,
    value: old
  };
  const $value = modified.state;
  counter = $value;
  previous = modified.value;
  const current = counter;
  return {
    previous,
    current
  };
}
export function advance($cursor) {
  if ($cursor.tag === "Cursor") {
    const { _1: f, _2: counter } = $cursor;
    return () => {
      const i = counter.value;
      const section319 = counter.value;
      const $value = section319 + (1 | 0) | 0;
      counter.value = $value;
      return f(i);
    };
  } else {
    throw $runtime.patternFailure();
  }
}
export function pair(left) {
  return (right) => {
    const $function = Data_Semiring.add(Data_Semiring.semiringInt);
    if (!(left.tag === "Cursor")) {
      throw $runtime.patternFailure();
    }
    const { _1: f, _2: counter } = left;
    if (!(right.tag === "Cursor")) {
      throw $runtime.patternFailure();
    }
    const { _1: f$1, _2: counter$1 } = right;
    return () => {
      let $function$1;
      let $value;
      const i = counter.value;
      const section319 = counter.value;
      const $value$1 = section319 + (1 | 0) | 0;
      counter.value = $value$1;
      $value = f(i);
      $function$1 = $function($value);
      let $argument;
      const i$1 = counter$1.value;
      const section319$1 = counter$1.value;
      const $value$2 = section319$1 + (1 | 0) | 0;
      counter$1.value = $value$2;
      $argument = f$1(i$1);
      return $function$1($argument);
    };
  };
}
export function peek($cursor) {
  if ($cursor.tag === "Cursor") {
    const { _1: f, _2: counter } = $cursor;
    return () => {
      const i = counter.value;
      return f(i);
    };
  } else {
    throw $runtime.patternFailure();
  }
}
export function triple(cursor) {
  const $action = peek(cursor);
  return () => {
    const a = $action();
    const $action$1 = peek(cursor);
    const b = $action$1();
    const $action$2 = peek(cursor);
    const c = $action$2();
    return (a + b | 0) + c | 0;
  };
}
export function capture(observe) {
  const $value = observe(1 | 0);
  let counter = $value;
  const before = counter;
  const $value$1 = observe(2 | 0);
  const after = counter = $value$1;
  return (n) => (n + before | 0) - after | 0;
}
export function remaining(counter) {
  const composeOuter = Data_Function.flip(Control_Monad_ST_Internal.modify)(counter);
  const composeInner = Data_Ring.sub(Data_Ring.ringInt);
  return (composeArgument) => composeOuter(composeInner(composeArgument));
}
export function reverseSign(counter) {
  const composeOuter = Data_Function.flip(Control_Monad_ST_Internal.modify)(counter);
  const composeInner = Data_Function.const(Data_Ring.negate(Data_Ring.ringInt));
  return (composeArgument) => composeOuter(composeInner(composeArgument));
}
