import * as Methods from "../Methods/index.js";
import * as Other from "../Other/index.js";
export function direct(x) {
  return Methods.inspect(x);
}
export function detached(x) {
  const inspect = Methods.inspect;
  return inspect(x);
}
export function increment(x) {
  return x + (1 | 0) | 0;
}
export function hidden(x) {
  return Methods.hiddenAlias(x);
}
export function external(x) {
  return Methods.externalAlias(x);
}
export function ordinary(x) {
  return Methods.ordinaryAlias(x);
}
export function caseArgument(x) {
  const inspect = Methods.inspect;
  let $result;
  $case: {
    if (x === (0 | 0)) {
      $result = 1 | 0;
      break $case;
    }
    $result = x + (2 | 0) | 0;
    break $case;
  }
  return inspect($result);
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
  return { step: Other.inspect }.step(n) + (1 | 0) | 0;
}
export function selected(n) {
  const inspect = Other.inspect;
  return inspect(n);
}
export function passed(n) {
  const inspect = Other.inspect;
  return inspect(n);
}
export function passedImport(n) {
  const inspect = Methods.inspect;
  return inspect(n);
}
export function selectedFrom(record) {
  return (n) => {
    return Methods.select(record)(n);
  };
}
export const local = Methods.inspectAlias;
export const alias = Methods.inspect;
export const ops = { step: Other.inspect };
