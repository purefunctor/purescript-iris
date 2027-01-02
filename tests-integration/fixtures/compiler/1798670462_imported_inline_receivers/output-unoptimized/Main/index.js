import * as Receiver from "../Receiver/index.js";
export function checked(x) {
  return Receiver.checked(x);
}
export function directAlias(x) {
  return Receiver.inspectAlias(x);
}
export function repeated(x) {
  return Receiver.checked(Receiver.checked(x));
}
export function viaAlias(x) {
  return Receiver.viaAlias(x);
}
export function viaPartial(x) {
  return Receiver.viaPartial(x);
}
export function callback(x) {
  return Receiver.invoke(Receiver.inspect)(x);
}
export function nested(x) {
  return Receiver.inspect(Receiver.invoke(Receiver.inspect)(x));
}
export function uncurried(x) {
  const $function = Receiver.invoke2(Receiver.difference);
  const n = Receiver.inspect(x);
  const $result = n + n | 0;
  return $function($result)(3 | 0);
}
export function run(f) {
  return (x) => {
    return f(x);
  };
}
export function composed(x) {
  return run(Receiver.composeWith((n) => n + (1 | 0) | 0))(x);
}
export function addLimit(x) {
  return Receiver.addLimit(x);
}
