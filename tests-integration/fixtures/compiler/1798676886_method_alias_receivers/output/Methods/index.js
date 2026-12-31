import * as $foreign from "./foreign.js";
export function increment(x) {
  return x + (1 | 0) | 0;
}
export function check(dictionary) {
  return dictionary.check;
}
export function bump(dictionary) {
  return dictionary.bump;
}
export const inspect = $foreign["inspect"];
export const checkInt = {
  check: inspect,
  bump: increment
};
export const inspectAlias = checkInt.check;
export const incrementAlias = checkInt.bump;
