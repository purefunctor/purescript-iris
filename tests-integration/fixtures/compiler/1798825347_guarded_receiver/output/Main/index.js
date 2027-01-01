export function literal(row) {
  let $result;
  $case: {
    const target = row;
    $result = target.run;
    break $case;
  }
  return $result(7 | 0);
}
export function folded(row) {
  return row.run(7 | 0);
}
export function selected(row) {
  return row.run(7 | 0);
}
export function later(row) {
  return row.other(7 | 0);
}
export function matched(row) {
  return row.run(7 | 0);
}
export function nested(b) {
  return (row) => {
    const run = row.run;
    if (b) {
      return run(7 | 0);
    } else {
      return run(7 | 0);
    }
  };
}
