import * as Data_Show from "../Data.Show/index.js";
export function same(value) {
  return ($a) => {
    return value;
  };
}
function $tail_advance_render($state, $argument0, $argument1) {
  while (true) {
    switch ($state) {
      // advance
      case 0: {
        const $currentArgument0 = $argument0;
        $argument0 = $currentArgument0;
        $argument1 = same($currentArgument0)($currentArgument0);
        $state = 1;
        continue;
      }
      // render
      case 1: {
        const $currentArgument0$1 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument0$1 === (0 | 0)) {
          return /* @__PURE__ */ showIntDictShow($currentArgument1);
        } else {
          $argument0 = $currentArgument0$1 - (1 | 0) | 0;
          $argument1 = null;
          $state = 0;
          continue;
        }
      }
    }
  }
}
export function advance(count) {
  return $tail_advance_render(0, count, null);
}
export function render(count$1) {
  return (value) => {
    return $tail_advance_render(1, count$1, value);
  };
}
function $tail_advanceLocal_renderLocal($state, $argument0, $argument1) {
  while (true) {
    switch ($state) {
      // advanceLocal
      case 0: {
        const $currentArgument0 = $argument0;
        $argument0 = $currentArgument0;
        $argument1 = same($currentArgument0)($currentArgument0);
        $state = 1;
        continue;
      }
      // renderLocal
      case 1: {
        const $currentArgument0$1 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument0$1 === (0 | 0)) {
          return /* @__PURE__ */ ((other) => /* @__PURE__ */ Data_Show.show(Data_Show.showBoolean)(other) + /* @__PURE__ */ Data_Show.show(/* @__PURE__ */ Data_Show.showArray(Data_Show.showInt))([$currentArgument1]))(true);
        } else {
          $argument0 = $currentArgument0$1 - (1 | 0) | 0;
          $argument1 = null;
          $state = 0;
          continue;
        }
      }
    }
  }
}
export function advanceLocal(count) {
  return $tail_advanceLocal_renderLocal(0, count, null);
}
export function renderLocal(count$1) {
  return (value) => {
    return $tail_advanceLocal_renderLocal(1, count$1, value);
  };
}
export function annotated(count) {
  if (count === (0 | 0)) {
    return "done";
  } else {
    return /* @__PURE__ */ showIntDictShow(inferred(count - (1 | 0) | 0));
  }
}
export function inferred(count) {
  if (annotated(count) === "done") {
    return 0 | 0;
  } else {
    return count;
  }
}
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
