export function co(coercibleABDict) {
  return (x) => {
    let $argument0 = coercibleABDict;
    let $argument1 = x;
    while (true) {
      const $currentArgument0 = $argument0;
      const $currentArgument1 = $argument1;
      $argument0 = $currentArgument0;
      $argument1 = $currentArgument1;
      continue;
    }
  };
}
export function pong(a) {
  return ($int) => {
    return a;
  };
}
export function apply(n) {
  return conv(pong(n)(n));
}
export function conv(y) {
  return pong(/* @__PURE__ */ co({})(y))(apply(0 | 0));
}
