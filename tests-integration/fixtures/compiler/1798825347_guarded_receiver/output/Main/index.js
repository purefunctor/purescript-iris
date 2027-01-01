import * as $runtime from "../runtime.js";
export function literal(row) {
  return row.run(7 | 0);
}
export function substituted(row) {
  return ((b) => (b ? row.run : row.other)(7 | 0))(true);
}
export function scrutinee(row) {
  return ((b) => {
    let $result;
    $case: {
      if (b === true) {
        $result = row.run;
        break $case;
      }
      if (b === false) {
        $result = row.other;
        break $case;
      }
      throw $runtime.patternFailure();
    }
    return $result(7 | 0);
  })(true);
}
export function fallback(row) {
  return row.run(7 | 0);
}
export function folded(row) {
  let $result;
  $case: {
    {
      const target = row;
      if (true) {
        $result = target.run;
        break $case;
      }
    }
    $result = row.other;
    break $case;
  }
  return $result(7 | 0);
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
  let $result;
  $case: {
    if ((1 | 0) === (1 | 0)) {
      $result = row.run;
      break $case;
    }
    $result = row.other;
    break $case;
  }
  return $result(7 | 0);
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
