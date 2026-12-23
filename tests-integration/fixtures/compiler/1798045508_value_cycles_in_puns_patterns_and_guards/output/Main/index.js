import * as Data_Boolean from "../Data.Boolean/index.js";
import * as Data_Function from "../Data.Function/index.js";
export function step(n) {
  if (n > (3 | 0)) {
    return n;
  } else {
    return operations.step(n + (1 | 0) | 0);
  }
}
export function patternBeta(n) {
  if (n > (3 | 0)) {
    return n;
  } else {
    return patternAlpha(n + (1 | 0) | 0);
  }
}
export function guardBeta(n) {
  return guardAlpha(n);
}
export const operations = { step };
export const patternAlpha = (() => {
  const $scrutinee = {
    tag: "Tuple",
    _1: patternBeta,
    _2: 1 | 0
  };
  if ($scrutinee.tag === "Tuple") {
    const { _1: first } = $scrutinee;
    return first;
  } else {
    throw new Error("Pattern match failure");
  }
})();
export const guardAlpha = (() => {
  if (Data_Function.const(true)(guardBeta)) {
    return (n) => n;
  }
  if (Data_Boolean.otherwise) {
    return (n$1) => n$1 + (1 | 0) | 0;
  }
  throw new Error("Pattern match failure");
})();
