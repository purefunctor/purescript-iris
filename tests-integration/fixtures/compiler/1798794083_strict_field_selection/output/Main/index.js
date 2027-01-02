import * as $runtime from "../runtime.js";
import "../Data.Tuple/index.js";
export const Found = ($value0) => ({
  tag: "Found",
  _1: $value0
});
export const Missing = "Missing";
export function view(input) {
  return input.value;
}
export function first(read) {
  const a = read(5 | 0);
  const field = read(9 | 0);
  return a;
}
export function partial(read) {
  const a = read(1 | 0);
  const field = read(6 | 0);
  return (b) => a + b | 0;
}
export function combine(read) {
  const left = read(2 | 0);
  const right = read(8 | 0);
  return (right - left | 0) + right | 0;
}
export function select(read) {
  return {
    value: read(7 | 0),
    config: { limit: 4 | 0 }
  };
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
  const field = row.bias;
  const result = row.run;
  return result(7 | 0);
}
export function aliased(row) {
  const result = row.run;
  return result(7 | 0);
}
export function direct(row) {
  const field = row.bias;
  return row.run(7 | 0);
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
