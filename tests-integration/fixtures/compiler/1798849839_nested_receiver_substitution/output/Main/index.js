export function selected(row) {
  const run = row.run;
  return run(7 | 0);
}
export function operand(row) {
  const callback = row.run;
  return callback(7 | 0);
}
