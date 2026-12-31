import * as Methods from "../Methods/index.js";
import * as Other from "../Other/index.js";
import { privateInspect as Methods_privateInspect } from "../Methods/foreign.js";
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
  return Methods_privateInspect(x);
}
export function external(x) {
  return Other.inspect(x);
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
  return n * (3 | 0) | 0;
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
export const local = Methods.inspectAlias;
export const alias = Methods.inspect;
