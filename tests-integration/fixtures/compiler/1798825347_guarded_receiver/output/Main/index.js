export function literal(row) {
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
    const $scrutinee = { inner: { call: run } };
    {
      const target = $scrutinee.inner;
      if (b) {
        return target.call(7 | 0);
      }
    }
    return run(7 | 0);
  };
}
