export function keep(a) {
  return ($b) => {
    return a;
  };
}
export function increment(x) {
  return x;
}
export function beta(x) {
  return alpha(increment(x));
}
export function inferredBeta(x) {
  return inferredAlpha(increment(x));
}
export const alpha = keep(increment)(beta);
export const inferredAlpha = keep(increment)(inferredBeta);
