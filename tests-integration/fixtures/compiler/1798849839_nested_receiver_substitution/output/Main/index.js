export function selected(row) {
  return row.run(7 | 0);
}
export function conditional(row) {
  const callback = row.run;
  return callback(7 | 0);
}
export function guarded(row) {
  const run = row.run;
  return run(7 | 0);
}
export function alias(row) {
  const run = row.run;
  return run(7 | 0);
}
export function operand(row) {
  const callback = row.run;
  return callback(7 | 0);
}
