import * as $runtime from "../runtime.js";
import * as Data_Boolean from "../Data.Boolean/index.js";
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
    return row.run(f(7 | 0));
  };
}
export function indirect(row) {
  const run = row.run;
  return run(7 | 0);
}
export function dictionaryMethod(row) {
  return row.run(7 | 0);
}
export function constructorMethod(row) {
  return row.run(7 | 0);
}
export function partialMethod(row) {
  return row.run(7 | 0);
}
export function foldedMethod(row) {
  return row.run(7 | 0);
}
export function letArgument(row) {
  return (1 | 0) + row.run(7 | 0) | 0;
}
export function constantGuard(row) {
  const $left = 1 | 0;
  const run = row.run;
  const $result = run(7 | 0);
  return $left + $result | 0;
}
export function constantCase(row) {
  const $left = 1 | 0;
  const run = row.run;
  const $result = run(7 | 0);
  return $left + $result | 0;
}
export function falseBinding(row) {
  const run = row.run;
  return run(7 | 0);
}
export function guardFallback(i) {
  return (row) => {
    return ((flag) => {
      {
        if (flag) {
          const n = 7 | 0;
          if (Data_Boolean.otherwise) {
            const run = row.run;
            return run(n);
          }
        }
      }
      return 0 | 0;
    })(true);
  };
}
export function guardBranch(flag) {
  return (row) => {
    {
      const n = 7 | 0;
      if (flag) {
        return row.run(n);
      }
    }
    return 0 | 0;
  };
}
export function testedGuard(i) {
  return (row) => {
    if (i === (0 | 0)) {
      const n = 7 | 0;
      return row.run(n);
      if (Data_Boolean.otherwise) {
        return 0 | 0;
      }
    }
    return 0 | 0;
  };
}
export function laterGuard(i) {
  return (flag) => {
    return (row) => {
      if (i === (0 | 0)) {
        if (flag) {
          return 1 | 0;
        }
        const n = 7 | 0;
        if (Data_Boolean.otherwise) {
          return row.run(n);
        }
      }
      return 0 | 0;
    };
  };
}
export function afterGuard(i) {
  return (flag) => {
    return (row) => {
      return ((b) => {
        if (flag === true) {
          const n = i;
          if (n === (9 | 0)) {
            return 0 | 0;
          }
        }
        if (b === true) {
          return row.run(7 | 0);
        }
        return 1 | 0;
      })(true);
    };
  };
}
export function falseArgument(row) {
  const run = row.run;
  return run(7 | 0);
}
export function foldedGuard(row) {
  const run = row.run;
  return run(7 | 0);
}
export function consecutiveGuards(row) {
  return ((b) => {
    {
      if (b) {
        if (b) {
          const n = 7 | 0;
          const run = row.run;
          return run(n);
        }
      }
    }
    return 0 | 0;
  })(true);
}
export function patternFallback(i) {
  return (active) => {
    return (row) => {
      if (i === (0 | 0)) {
        const n = i;
        if (active) {
          return n;
        }
      }
      return row.run(7 | 0);
    };
  };
}
export function booleanFallback(i) {
  return (a) => {
    return (b) => {
      return (row) => {
        if (i === (0 | 0)) {
          if (a) {
            if (b) {
              return 1 | 0;
            }
          }
        }
        return row.run(7 | 0);
      };
    };
  };
}
export function interveningGuard(i) {
  return (a) => {
    return (b) => {
      return (row) => {
        if (i === (0 | 0)) {
          const n = i;
          if (a) {
            return n;
          }
          if (b) {
            return 1 | 0;
          }
        }
        const run = row.run;
        return run(7 | 0);
      };
    };
  };
}
export function operandMethod(row) {
  const $left = 1 | 0;
  const run = row.run;
  const $result = run(7 | 0);
  return $left + $result | 0;
}
export function tupleFallback(i) {
  return (active) => {
    return (row) => {
      const $scrutinee = {
        tag: "Tuple",
        _1: i,
        _2: 7 | 0
      };
      if ($scrutinee.tag === "Tuple" && $scrutinee._1 === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      if ($scrutinee.tag === "Tuple") {
        const run = row.run;
        return run($scrutinee._2);
      }
      throw $runtime.patternFailure();
    };
  };
}
export function recordFallback(f) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n: f(7 | 0) };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const n = $scrutinee.n;
      const run = row.run;
      return run(n);
    };
  };
}
export function afterStatement(i) {
  return (row) => {
    if (i === (0 | 0)) {
      return 1 | 0;
    }
    return row.run(7 | 0);
  };
}
export function caseArgument(row) {
  const run = row.run;
  return run(7 | 0);
}
