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
  return Methods.ordinaryAlias(x);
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
  return alias($result);
}
export function step(n) {
  return /* @__PURE__ */ Math.imul(n, 3 | 0);
}
export function named(n) {
  return Methods.withOps({ step })(n);
}
export function imported(n) {
  return Methods.withOps({ step: Methods.increment })(n);
}
export function foreignStep(n) {
  return Methods.withOps({ step: Other.inspect })(n);
}
export function selected(n) {
  return Methods.select(ops)(n);
}
export function passed(n) {
  return Methods.pass(ops.step)(n);
}
export function passedImport(n) {
  return Methods.pass(Methods.inspect)(n);
}
export function selectedFrom(record) {
  return (n) => {
    return Methods.select(record)(n);
  };
}
export const local = Methods.inspectAlias;
export const alias = Methods.inspect;
export const ops = { step: Other.inspect };
