export function callee(x) {
  const ignored = caller(x);
  return true;
}
export function caller(x) {
  const ignored = callee(1 | 0);
  return false;
}
export function first(x) {
  const ignored = second(1 | 0);
  return false;
}
export function second(x) {
  const ignored = first(x);
  return true;
}
