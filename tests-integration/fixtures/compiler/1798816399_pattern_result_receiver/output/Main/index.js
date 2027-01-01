export function returned(row) {
  const result = row.run;
  return result(7 | 0);
}
export function computed(make) {
  const result = make(1 | 0).run;
  return result(7 | 0);
}
export function named(row) {
  const result = row.run;
  return result(7 | 0);
}
export function record(row) {
  const result = row.run;
  return result(7 | 0);
}
export function array(row) {
  const result = row.run;
  return result(7 | 0);
}
export function erased(row) {
  return row.run(7 | 0);
}
export function direct(row) {
  return row.run(7 | 0);
}
