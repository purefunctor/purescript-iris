import * as Receiver from "../Receiver/index.js";
export function checked(x) {
  const inspect = Receiver.inspect;
  const $result = inspect(x);
  return $result + (1 | 0) | 0;
}
export function directAlias(x) {
  return Receiver.inspect(x);
}
export function repeated(x) {
  const inspect = Receiver.inspect;
  const $result$1 = inspect(x);
  const $result = inspect($result$1 + (1 | 0) | 0);
  return $result + (1 | 0) | 0;
}
export function viaAlias(x) {
  const inspect = Receiver.inspect;
  return inspect(x);
}
export function viaPartial(x) {
  const partial = Receiver.partial;
  const $result = partial(x);
  return $result + (1 | 0) | 0;
}
export function callback(x) {
  const inspect = Receiver.inspect;
  return inspect(x);
}
export function nested(x) {
  const inspect = Receiver.inspect;
  const $result = inspect(x);
  return Receiver.inspect($result);
}
export function uncurried(x) {
  const difference = Receiver.difference;
  const n = Receiver.inspect(x);
  const $result = n + n | 0;
  return difference($result, 3 | 0);
}
export function run(f) {
  return (x) => {
    return f(x);
  };
}
export function composed(x) {
  const partial = Receiver.partial;
  return /* @__PURE__ */ partial(x + (1 | 0) | 0);
}
export function addLimit(x) {
  return x + Receiver.limit | 0;
}
