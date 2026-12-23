export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function wrap(boxed) {
  let $argument0 = boxed;
  while (true) {
    const $currentArgument0 = $argument0;
    $argument0 = $currentArgument0;
    continue;
  }
}
export function monomorphic(x) {
  return ($string) => {
    return x;
  };
}
export const kept = {
  tag: "Box",
  _1: (x) => ($b) => x
};
export const accepted = wrap(kept)(monomorphic)("s");
