export function keep(a) {
  return ($b) => {
    return a;
  };
}
export function beta(x) {
  return alpha(x);
}
export const alpha = keep((x) => x)((x$1) => beta(x$1));
