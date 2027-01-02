import * as Other from "../Other/index.js";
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
export function hidden(dictionary) {
  return dictionary.hidden;
}
export function external(dictionary) {
  return dictionary.external;
}
export function withOps(ops) {
  return (n) => {
    return ops.step(n) + (1 | 0) | 0;
  };
}
export function select(ops) {
  return ops.step;
}
export function pass(a) {
  return a;
}
export const inspect = $foreign["inspect"];
const privateInspect = $foreign["privateInspect"];
export const checkInt = {
  check: inspect,
  bump: increment,
  hidden: privateInspect,
  external: Other.inspect
};
export const inspectAlias = /* @__PURE__ */ check(checkInt);
export const incrementAlias = /* @__PURE__ */ bump(checkInt);
export const hiddenAlias = /* @__PURE__ */ hidden(checkInt);
export const externalAlias = /* @__PURE__ */ external(checkInt);
export const ordinaryAlias = Other.inspect;
