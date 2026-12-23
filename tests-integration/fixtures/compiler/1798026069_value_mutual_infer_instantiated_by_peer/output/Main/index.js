export function callee(x) {
  const ignored = caller(x);
  return true;
}
export function caller(x) {
  const ignored = callee(1 | 0);
  return false;
}
export function callerFirst(x) {
  const ignored = calleeSecond(1 | 0);
  return false;
}
export function calleeSecond(x) {
  const ignored = callerFirst(x);
  return true;
}
