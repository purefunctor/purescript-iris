export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function one(boxed) {
  let $argument0 = boxed;
  while (true) {
    const $currentArgument0 = $argument0;
    $argument0 = $currentArgument0;
    continue;
  }
}
export function make(x) {
  let $argument0 = x;
  while (true) {
    const $currentArgument0 = $argument0;
    $argument0 = $currentArgument0;
    continue;
  }
}
export function pick(boxed) {
  let $argument0 = boxed;
  while (true) {
    const $currentArgument0 = $argument0;
    $argument0 = $currentArgument0;
    continue;
  }
}
export function take($box) {
  return 0 | 0;
}
export function rightForall(x) {
  return take(make(x));
}
export function discard($a) {
  return 0 | 0;
}
export function oneOf(boxed) {
  return (x) => {
    let $argument0 = boxed;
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
export const identities = {
  tag: "Box",
  _1: (x) => x
};
export const leftForall = one(identities);
export const bothForall = pick(identities);
export const discarded = discard(one(identities));
export const discardedInfix = discard(oneOf(identities)(1 | 0));
