import * as Data_Show from "../Data.Show/index.js";
export function get(consValueTailRowDict) {
  return (record) => record.x;
}
export function widen(unionLeftRightUnionDict) {
  return ($proxy) => (record) => record;
}
export function same(value) {
  return ($a) => {
    return value;
  };
}
function $tail_advanceField_field($state, $argument0, $argument1) {
  while (true) {
    switch ($state) {
      // advanceField
      case 0: {
        const $currentArgument0 = $argument0;
        $argument0 = $currentArgument0;
        $argument1 = same({
          x: $currentArgument0,
          y: true
        })({
          x: 0 | 0,
          y: false
        });
        $state = 1;
        continue;
      }
      // field
      case 1: {
        const $currentArgument0$1 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument0$1 === (0 | 0)) {
          return /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(/* @__PURE__ */ get({})($currentArgument1));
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
export function advanceField(count) {
  return $tail_advanceField_field(0, count, null);
}
export function field(count$1) {
  return (record) => {
    return $tail_advanceField_field(1, count$1, record);
  };
}
function $tail_advanceUnion_union($state, $argument0, $argument1) {
  while (true) {
    switch ($state) {
      // advanceUnion
      case 0: {
        const $currentArgument0 = $argument0;
        $argument0 = $currentArgument0;
        $argument1 = same({ x: $currentArgument0 })({ x: 0 | 0 });
        $state = 1;
        continue;
      }
      // union
      case 1: {
        const $currentArgument0$1 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument0$1 === (0 | 0)) {
          return (/* @__PURE__ */ widen({})("Proxy")($currentArgument1)).x;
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
export function advanceUnion(count) {
  return $tail_advanceUnion_union(0, count, null);
}
export function union(count$1) {
  return (record) => {
    return $tail_advanceUnion_union(1, count$1, record);
  };
}
