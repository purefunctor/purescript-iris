export const Proxy = "Proxy";
export function dependent(x) {
  return ($proxy) => {
    return x;
  };
}
export function independent(x) {
  return ($proxy) => {
    return x;
  };
}
export function erased(x) {
  return ($proxy) => {
    return x;
  };
}
export function cycle(x) {
  return dependent(x)(x);
}
export function valid(x) {
  return independent(x)(x);
}
export function ignored(x) {
  return erased(x)(x);
}
