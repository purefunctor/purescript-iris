import * as Data_Array from "../Data.Array/index.js";
export function usesConcreteVariable(size) {
  return ((value) => (($a) => size)(value))("text");
}
export const helper = ((values) => ((values$1) => Data_Array.reverse(Data_Array.reverse(values$1)))(values))([1 | 0, 2 | 0]);
export const chain = /* @__PURE__ */ (() => {
  const once = (values) => {
    return Data_Array.reverse(values);
  };
  return ((values$1) => ((values$2) => once(once(once(values$2))))(values$1))([1 | 0, 2 | 0]);
})();
export const mutuallyRecursive = /* @__PURE__ */ (() => {
  const $tail_dropEven_dropOdd = ($state, $argument0, $argument1) => {
    while (true) {
      switch ($state) {
        // dropEven
        case 0: {
          const $currentArgument0 = $argument0;
          const $currentArgument1 = $argument1;
          if ($currentArgument0 === (0 | 0)) {
            return $currentArgument1;
          } else {
            $argument0 = $currentArgument0 - (1 | 0) | 0;
            $argument1 = $currentArgument1;
            $state = 1;
            continue;
          }
        }
        // dropOdd
        case 1: {
          const $currentArgument0$1 = $argument0;
          const $currentArgument1$1 = $argument1;
          if ($currentArgument0$1 === (0 | 0)) {
            return $currentArgument1$1;
          } else {
            $argument0 = $currentArgument0$1 - (1 | 0) | 0;
            $argument1 = Data_Array.drop(1 | 0)($currentArgument1$1);
            $state = 0;
            continue;
          }
        }
      }
    }
  };
  const dropEven = (count) => {
    return (values) => {
      return $tail_dropEven_dropOdd(0, count, values);
    };
  };
  const dropOdd = (count$1) => {
    return (values$1) => {
      return $tail_dropEven_dropOdd(1, count$1, values$1);
    };
  };
  return ((values$2) => dropOdd(3 | 0)(values$2))([
    1 | 0,
    2 | 0,
    3 | 0
  ]);
})();
export const callsSignature = /* @__PURE__ */ (() => {
  const size = (values) => {
    if (Data_Array.null(values)) {
      return 0 | 0;
    } else {
      return (1 | 0) + rest(values) | 0;
    }
  };
  const rest = (values$1) => {
    return size(Data_Array.drop(1 | 0)(values$1));
  };
  return size([
    1 | 0,
    2 | 0,
    3 | 0
  ]);
})();
export const usedInSignedFunction = /* @__PURE__ */ (() => {
  const measure = (values) => {
    return values.length;
  };
  return ((value) => value + measure([]) | 0)(1 | 0) + ((values$1) => measure(values$1))([1 | 0]) | 0;
})();
