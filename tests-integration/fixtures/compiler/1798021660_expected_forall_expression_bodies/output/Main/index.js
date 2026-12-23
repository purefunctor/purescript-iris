export const Effect = "Effect";
export const Nothing = "Nothing";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export function lambdaBody($int) {
  return swap;
}
export function letBody($int) {
  const size = 1 | 0;
  return swap;
}
export function nestedBodies($int) {
  const size = 1 | 0;
  return ($int$1) => swap;
}
export function localLambdaBody(size) {
  const local = ($int) => {
    return swap;
  };
  return size;
}
export function updateBody(f) {
  return (y) => {
    return {
      ...y,
      transform: f
    };
  };
}
export const swap = "Effect";
