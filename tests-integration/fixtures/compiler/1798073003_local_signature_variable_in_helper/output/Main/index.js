export const applied = /* @__PURE__ */ (() => {
  const $tail_other_size = ($state, $argument0) => {
    while (true) {
      switch ($state) {
        // other
        case 0: {
          const $currentArgument0 = $argument0;
          $argument0 = $currentArgument0;
          $state = 1;
          continue;
        }
        // size
        case 1: {
          const $currentArgument0$1 = $argument0;
          if (true) {
            return (($a) => 1 | 0)($currentArgument0$1);
          } else {
            $argument0 = $currentArgument0$1;
            $state = 0;
            continue;
          }
        }
      }
    }
  };
  const other = (value) => {
    return $tail_other_size(0, value);
  };
  const size = (value$1) => {
    return $tail_other_size(1, value$1);
  };
  return size(1 | 0);
})();
export const abstracted = /* @__PURE__ */ (() => {
  const $tail_other_size = ($state, $argument0) => {
    while (true) {
      switch ($state) {
        // other
        case 0: {
          const $currentArgument0 = $argument0;
          $argument0 = $currentArgument0;
          $state = 1;
          continue;
        }
        // size
        case 1: {
          const $currentArgument0$1 = $argument0;
          if (true) {
            return (($a) => 1 | 0)($currentArgument0$1);
          } else {
            $argument0 = $currentArgument0$1;
            $state = 0;
            continue;
          }
        }
      }
    }
  };
  const other = (value) => {
    return $tail_other_size(0, value);
  };
  const size = (value$1) => {
    return $tail_other_size(1, value$1);
  };
  return size(1 | 0);
})();
