import * as $runtime from "../runtime.js";
import * as Data_Tuple from "../Data.Tuple/index.js";
export const Found = ($value0) => ({
  tag: "Found",
  _1: $value0
});
export const Missing = "Missing";
export function view(input) {
  return Data_Tuple.fst({
    tag: "Tuple",
    _1: input.value,
    _2: (value) => {
      return {
        ...input,
        value
      };
    }
  });
}
export function first(read) {
  return Data_Tuple.fst({
    tag: "Tuple",
    _1: read(5 | 0),
    _2: read(9 | 0)
  });
}
export function partial(read) {
  return (($tuple) => {
    if ($tuple.tag === "Tuple") {
      const { _1: a } = $tuple;
      return (b) => {
        return a + b | 0;
      };
    } else {
      throw $runtime.patternFailure();
    }
  })({
    tag: "Tuple",
    _1: read(1 | 0),
    _2: read(6 | 0)
  });
}
export function combine(read) {
  const pair = {
    left: read(2 | 0),
    right: read(8 | 0)
  };
  const right = pair.right;
  const left = pair.left;
  return (right - left | 0) + right | 0;
}
export function select(read) {
  const row = {
    value: read(7 | 0),
    config: { limit: 4 | 0 }
  };
  if ((row.config.limit + (1 | 0) | 0) === (5 | 0)) {
    return row;
  } else {
    return {
      ...row,
      value: read(0 | 0)
    };
  }
}
export function invoke(make) {
  const pair = {
    run: make(2 | 0),
    bias: 4 | 0
  };
  return pair.run(3 | 0);
}
export function capture(read) {
  const $scrutinee = read(7 | 0);
  const x = $scrutinee;
  return (n) => (x + n | 0) + x | 0;
}
export function discarded(read) {
  const $scrutinee = read(9 | 0);
  const unused = $scrutinee;
  return 0 | 0;
}
export function detached(make) {
  let $result;
  const $scrutinee = make(2 | 0);
  $case: {
    const pair = $scrutinee;
    $result = pair.run;
    break $case;
  }
  return $result(3 | 0);
}
export function relayed(row) {
  let $result;
  const $scrutinee = {
    tag: "Tuple",
    _1: row,
    _2: row.bias
  };
  if ($scrutinee.tag === "Tuple") {
    $result = $scrutinee._1.run;
  } else {
    throw $runtime.patternFailure();
  }
  return $result(7 | 0);
}
export function aliased(row) {
  let $result;
  const $scrutinee = {
    tag: "Tuple",
    _1: row,
    _2: 0 | 0
  };
  if ($scrutinee.tag === "Tuple") {
    const f = $scrutinee._1.run;
    $result = f;
  } else {
    throw $runtime.patternFailure();
  }
  return $result(7 | 0);
}
export function direct(row) {
  const $scrutinee = {
    tag: "Tuple",
    _1: row,
    _2: row.bias
  };
  if ($scrutinee.tag === "Tuple") {
    const { _1: target } = $scrutinee;
    return target.run(7 | 0);
  } else {
    throw $runtime.patternFailure();
  }
}
export function choose(read) {
  const source = { result: {
    tag: "Found",
    _1: read(3 | 0)
  } };
  const checked = {
    source,
    audit: read(5 | 0)
  };
  const $scrutinee = checked.source.result;
  if ($scrutinee.tag === "Found") {
    const result = $scrutinee;
    return result;
  }
  if ($scrutinee === "Missing") {
    return {
      tag: "Found",
      _1: read(7 | 0)
    };
  }
  throw $runtime.patternFailure();
}
export function share(read) {
  const result = {
    tag: "Found",
    _1: read(9 | 0)
  };
  return {
    first: result,
    second: result
  };
}
