import * as $foreign from "./foreign.js";
export const Proxy = "Proxy";
export function escaping(proxy) {
  return make(proxy);
}
export function solvable(proxy) {
  return make(proxy);
}
export function constrained(coercibleHolderConstantPHolderDict) {
  return ($z) => 0 | 0;
}
export function consume(f) {
  return (n) => {
    return f(n);
  };
}
export const make = $foreign["make"];
export const escapingInfix = consume(constrained)(0 | 0);
