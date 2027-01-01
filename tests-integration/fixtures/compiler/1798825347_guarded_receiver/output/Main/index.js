import * as $runtime from "../runtime.js";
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
      return row.run($scrutinee._1);
    }
    throw $runtime.patternFailure();
  };
}
export function guardMethod(f) {
  return (row) => {
    const value = f(7 | 0);
    return row.run(value);
  };
}
export function helperMethod(row) {
  return row.run(8 | 0);
}
export function negativeMethod(row) {
  return row.run(-7 | 0);
}
export function directMethod(f) {
  return (row) => {
    const x = f(7 | 0);
    return row.run(x);
  };
}
export function projectedMethod(input) {
  return (row) => {
    const x = input.x;
    const run = row.run;
    return run(x);
  };
}
export function innerMethod(flag) {
  return (row) => {
    const $left = 1 | 0;
    let $result;
    if (flag) {
      const run = row.run;
      $result = run(7 | 0);
    } else {
      $result = 0 | 0;
    }
    return $left + $result | 0;
  };
}
export function constantMethod(row) {
  const $left = 1 | 0;
  const run = row.run;
  const $result = run(7 | 0);
  return $left + $result | 0;
}
