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
  return row.run(7 | 0);
}
export function curriedMethod(row) {
  return row.run(7 | 0);
}
export function nestedMethod(row) {
  return (1 | 0) + row.run(7 | 0) | 0;
}
