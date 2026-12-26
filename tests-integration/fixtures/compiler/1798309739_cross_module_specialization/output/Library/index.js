import * as $foreign from "./foreign.js";
export function capture(n) {
  return keep(observe(n));
}
export function keep(a) {
  return ($b) => {
    return a;
  };
}
export function twice(a) {
  return [a, a];
}
const observe = $foreign["observe"];
