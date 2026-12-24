export function keep(value) {
  return ($b) => {
    return value;
  };
}
export function zeta(x) {
  return keep(x)(start(0 | 0));
}
export function start(n) {
  return zeta(true) && zeta(n) === (0 | 0);
}
