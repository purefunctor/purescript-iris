import * as Methods from "../Methods/index.js";
import * as Other from "../Other/index.js";
export function direct(x) {
  return Methods.inspectAlias(x);
}
export function detached(x) {
  return local(x);
}
export function increment(x) {
  return Methods.incrementAlias(x);
}
export function hidden(x) {
  return Methods.hiddenAlias(x);
}
export function external(x) {
  return Methods.externalAlias(x);
}
export function ordinary(x) {
  return Other.inspect(x);
}
export function caseArgument(x) {
  let $result;
  $case: {
    if (x === (0 | 0)) {
      $result = 1 | 0;
      break $case;
    }
    $result = x + (2 | 0) | 0;
    break $case;
  }
  return Methods.inspect($result);
}
export function step(n) {
  return /* @__PURE__ */ Math.imul(n, 3 | 0);
}
export function named(n) {
  return /* @__PURE__ */ Math.imul(n, 3 | 0) + (1 | 0) | 0;
}
export function imported(n) {
  return n + (2 | 0) | 0;
}
export function foreignStep(n) {
  return Other.inspect(n) + (1 | 0) | 0;
}
export function selected(n) {
  return Other.inspect(n);
}
export function passed(n) {
  return Other.inspect(n);
}
export function passedImport(n) {
  return Methods.inspect(n);
}
export function selectedFrom(record) {
  return (n) => {
    return record.step(n);
  };
}
export const local = Methods.inspectAlias;
export const alias = Methods.inspect;
export const ops = { step: Other.inspect };
