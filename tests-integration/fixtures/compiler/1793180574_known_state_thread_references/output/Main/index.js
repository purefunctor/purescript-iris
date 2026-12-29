import * as $runtime from "../runtime.js";
import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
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
  const $function = Control_Monad_ST_Internal.run;
  return $function(() => {
    let counter = value;
    const section156 = counter;
    const $value = section156 * (2 | 0) | 0;
    counter = $value;
    const $value$1 = value + (1 | 0) | 0;
    const written = counter = $value$1;
    let next;
    const section184 = counter;
    const $value$2 = section184 * (10 | 0) | 0;
    next = counter = $value$2;
    const current = counter;
    return (written + next | 0) + current | 0;
  });
}
export function swapCounter(value) {
  const $function = Control_Monad_ST_Internal.run;
  return $function(() => {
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
  });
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
    const $function = /* @__PURE__ */ Data_Semiring.add(Data_Semiring.semiringInt);
    const $action = advance(left);
    const $argumentAction = advance(right);
    return () => {
      let $function$1;
      $function$1 = $function($action());
      return $function$1($argumentAction());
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
