import * as $runtime from "../runtime.js";
import "../Data.Semiring/index.js";
import "../Data.Unit/index.js";
export function literal(row) {
  return row.run(7 | 0);
}
export function substituted(row) {
  return row.run(7 | 0);
}
export function scrutinee(row) {
  return row.run(7 | 0);
}
export function fallback(row) {
  return row.run(7 | 0);
}
export function folded(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function selected(row) {
  const result = row.run;
  return result(7 | 0);
}
export function later(row) {
  const result = row.other;
  return result(7 | 0);
}
export function matched(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function nested(b) {
  return (row) => {
    const run = row.run;
    if (b) {
      return { call: run }.call(7 | 0);
    } else {
      return run(7 | 0);
    }
  };
}
export function named(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function curried(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function passed(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function unpacked(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function projected(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function aliased(row) {
  return row.run(7 | 0);
}
export function shadowed(row) {
  return row.run(7 | 0);
}
export function bound(row) {
  return row.run(7 | 0);
}
export function destructured(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function multiple(row) {
  return row.run(7 | 0);
}
export function guardAlias(row) {
  return row.run(7 | 0);
}
export function localMethod(row) {
  return row.run(7 | 0);
}
export function passedMethod(row) {
  return row.run(7 | 0);
}
export function literalArgument(row) {
  return row.run(7 | 0);
}
export function namedLiteral(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function curriedMethod(row) {
  const run = row.run;
  return run(7 | 0);
}
export function nestedMethod(row) {
  const $left = 1 | 0;
  const run = row.run;
  const $result = run(7 | 0);
  return $left + $result | 0;
}
export function branchMethod(flag) {
  return (row) => {
    if (flag) {
      return row.run(7 | 0);
    } else {
      const run = row.run;
      return run(8 | 0);
    }
  };
}
export function caseMethod(input) {
  return (row) => {
    if (input.tag === "Just") {
      return row.run(input._1);
    }
    const run = row.run;
    return run(8 | 0);
  };
}
export function aliasMethod(row) {
  return row.run(7 | 0);
}
export function strictMethod(f) {
  return (row) => {
    const x = f(7 | 0);
    const run = row.run;
    return run(x);
  };
}
export function productMethod(f) {
  return (row) => {
    const $scrutinee = {
      tag: "Tuple",
      _1: f(7 | 0),
      _2: 0 | 0
    };
    if ($scrutinee.tag === "Tuple") {
      const run = row.run;
      return run($scrutinee._1);
    }
    throw $runtime.patternFailure();
  };
}
export function guardMethod(f) {
  return (row) => {
    const value = f(7 | 0);
    const run = row.run;
    return run(value);
  };
}
export function helperMethod(row) {
  const run = row.run;
  return run(8 | 0);
}
export function negativeMethod(row) {
  const run = row.run;
  return run(-7 | 0);
}
export function directMethod(f) {
  return (row) => {
    const x = f(7 | 0);
    const run = row.run;
    return run(x);
  };
}
export function projectedMethod(input) {
  return (row) => {
    const x = input.x;
    return row.run(x);
  };
}
export function innerMethod(flag) {
  return (row) => {
    return (1 | 0) + (flag ? row.run(7 | 0) : 0 | 0) | 0;
  };
}
export function constantMethod(row) {
  const $left = 1 | 0;
  const run = row.run;
  const $result = run(7 | 0);
  return $left + $result | 0;
}
export function flipped(f) {
  return (row) => {
    const run = row.run;
    return run(f(7 | 0));
  };
}
export function indirect(row) {
  const run = row.run;
  return run(7 | 0);
}
export function dictionaryMethod(row) {
  const run = row.run;
  return run(7 | 0);
}
export function constructorMethod(row) {
  const run = row.run;
  return run(7 | 0);
}
export function partialMethod(row) {
  const run = row.run;
  return run(7 | 0);
}
export function foldedMethod(row) {
  const run = row.run;
  return run(7 | 0);
}
export function letArgument(row) {
  const $left = 1 | 0;
  const run = row.run;
  const $result = run(7 | 0);
  return $left + $result | 0;
}
export function constantGuard(row) {
  return (1 | 0) + row.run(7 | 0) | 0;
}
export function constantCase(row) {
  return (1 | 0) + row.run(7 | 0) | 0;
}
