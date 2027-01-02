import "../Data.Unit/index.js";
import "../Stream/index.js";
export function before(n) {
  return plain(n + (1 | 0) | 0);
}
export function plain(limit) {
  const loop = (i) => {
    return (n) => {
      let $argument0 = i;
      let $argument1 = n;
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument0 >= limit) {
          return $currentArgument1;
        } else {
          $argument0 = $currentArgument0 + (1 | 0) | 0;
          $argument1 = $currentArgument1 + (1 | 0) | 0;
          continue;
        }
      }
    };
  };
  return loop(0 | 0)(0 | 0);
}
export function after(n) {
  const limit = n + (1 | 0) | 0;
  const loop = (i) => {
    return (n$1) => {
      let $argument0 = i;
      let $argument1 = n$1;
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument0 >= limit) {
          return $currentArgument1;
        } else {
          $argument0 = $currentArgument0 + (1 | 0) | 0;
          $argument1 = $currentArgument1 + (1 | 0) | 0;
          continue;
        }
      }
    };
  };
  return loop(0 | 0)(0 | 0);
}
export function destructured(limit) {
  let $result;
  const loop = (i) => {
    return (n) => {
      let $argument0 = i;
      let $argument1 = n;
      while (true) {
        const $currentArgument0 = $argument0;
        const $currentArgument1 = $argument1;
        if ($currentArgument0 >= limit) {
          return $currentArgument1;
        } else {
          $argument0 = $currentArgument0 + (1 | 0) | 0;
          $argument1 = $currentArgument1 + (1 | 0) | 0;
          continue;
        }
      }
    };
  };
  $result = loop(0 | 0)(0 | 0);
  return $result - (2 | 0) | 0;
}
