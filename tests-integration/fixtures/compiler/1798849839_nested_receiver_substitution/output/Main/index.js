export function selected(row) {
  return row.run(7 | 0);
}
export function operand(row) {
  const callback = row.run;
  return callback(7 | 0);
}
