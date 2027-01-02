import * as Receiver from "../Receiver/index.js";
export function checked(x) {
  return Receiver.inspect(x) + (1 | 0) | 0;
}
export function directAlias(x) {
  return Receiver.inspect(x);
}
export function repeated(x) {
  return Receiver.inspect(Receiver.inspect(x) + (1 | 0) | 0) + (1 | 0) | 0;
}
export function viaAlias(x) {
  return Receiver.inspect(x);
}
export function viaPartial(x) {
  const partial = Receiver.partial;
  const $result = partial(x);
  return $result + (1 | 0) | 0;
}
export function callback(x) {
  return Receiver.inspect(x);
}
export function nested(x) {
  return Receiver.inspect(Receiver.inspect(x));
}
export function uncurried(x) {
  const n = Receiver.inspect(x);
  const $result = n + n | 0;
  return Receiver.difference($result, 3 | 0);
}
export function run(f) {
  return (x) => {
    return f(x);
  };
}
export function composed(x) {
  const partial = Receiver.partial;
  return partial(x + (1 | 0) | 0);
}
export function addLimit(x) {
  return x + Receiver.limit | 0;
}
