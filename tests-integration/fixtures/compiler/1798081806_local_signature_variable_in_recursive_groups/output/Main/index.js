import * as $foreign from "./foreign.js";
export function keep(value) {
  return ($b) => {
    return value;
  };
}
export function recursive(size) {
  const $tail_second_first = ($state, $argument0) => {
    while (true) {
      switch ($state) {
        // second
        case 0: {
          const $currentArgument0 = $argument0;
          $argument0 = $currentArgument0;
          $state = 1;
          continue;
        }
        // first
        case 1: {
          const $currentArgument0$1 = $argument0;
          $argument0 = $currentArgument0$1;
          $state = 0;
          continue;
        }
      }
    }
  };
  const second = (value) => {
    return $tail_second_first(0, value);
  };
  const first = (value$1) => {
    return $tail_second_first(1, value$1);
  };
  return size;
}
export function exchanges($int) {
  const swap = (value) => {
    return exchange(sharedCell)(value);
  };
  return {
    first: swap(1 | 0),
    second: swap("text")
  };
}
export const newRef = $foreign["newRef"];
export const exchange = $foreign["exchange"];
export const sharedCell = keep(newRef("Nothing"))(($argument0) => exchanges);
export const annotatedBody = /* @__PURE__ */ (() => {
  const cell = newRef("Nothing");
  const innerPeer = (value) => {
    return keep(exchange(cell)(value))(($argument0) => inner(value));
  };
  const inner = (value$1) => {
    return innerPeer(value$1);
  };
  return keep(inner(1 | 0))(inner("text"));
})();
export const localGroup = /* @__PURE__ */ (() => {
  const innerPeer = (value) => {
    return keep(value)(($argument0) => inner(value));
  };
  const inner = (value$1) => {
    return innerPeer(value$1);
  };
  return 1 | 0;
})();
export const unsignedPeer = /* @__PURE__ */ (() => {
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
