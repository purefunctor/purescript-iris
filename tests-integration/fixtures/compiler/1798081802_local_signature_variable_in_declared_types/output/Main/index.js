export function ignoredParameter($unit) {
  const size = (value) => {
    return (($a) => 1 | 0)(value);
  };
  return size(1 | 0) + size("a") | 0;
}
export function lambda($unit) {
  const size = (value) => {
    return (($a) => 1 | 0)(value);
  };
  return size(1 | 0) + size("a") | 0;
}
export function literal($unit) {
  const none = [];
  return ((value) => [...none, value])(1 | 0).length;
}
export function matched($unit) {
  const $scrutinee = ($a) => 1 | 0;
  const one = $scrutinee;
  const size = (value) => {
    return one(value);
  };
  return size(1 | 0) + size("a") | 0;
}
export function recursiveGroup($unit) {
  const $tail_other_size = ($state, $argument0) => {
    while (true) {
      switch ($state) {
        // other
        case 0: {
          const $currentArgument0 = $argument0;
          $argument0 = $currentArgument0 + (1 | 0) | 0;
          $state = 1;
          continue;
        }
        // size
        case 1: {
          const $currentArgument0$1 = $argument0;
          if (true) {
            return (($a) => 1 | 0)($currentArgument0$1);
          } else {
            $argument0 = 1 | 0;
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
  return size(1 | 0) + size("a") | 0;
}
export function annotatedBody($unit) {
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
  return size(1 | 0) + size("a") | 0;
}
export function ignoredPeerParameter($unit) {
  const $tail_size_one = ($state, $argument0) => {
    while (true) {
      switch ($state) {
        // size
        case 0: {
          const $currentArgument0 = $argument0;
          $argument0 = $currentArgument0;
          $state = 1;
          continue;
        }
        // one
        case 1: {
          const $currentArgument0$1 = $argument0;
          if (true) {
            return 1 | 0;
          } else {
            $argument0 = 1 | 0;
            $state = 0;
            continue;
          }
        }
      }
    }
  };
  const size = (value) => {
    return $tail_size_one(0, value);
  };
  const one = ($a) => {
    return $tail_size_one(1, $a);
  };
  return size(1 | 0) + size("a") | 0;
}
export function unusedWildcard($unit) {
  const identity = (value) => {
    return value;
  };
  return 1 | 0;
}
