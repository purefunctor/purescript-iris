import "../Data.Array/index.js";
export function sample(read) {
  const values = [
    read(7 | 0),
    12 | 0,
    read(3 | 0)
  ];
  const index = values.length - (2 | 0) | 0;
  const score = index < (0 | 0) || index >= values.length ? 0 | 0 : values[index] + values.length | 0;
  return {
    values,
    score
  };
}
export function choose(read) {
  const values = [read(2 | 0), read(4 | 0)];
  if (values.length === (2 | 0)) {
    return values;
  } else {
    return [];
  }
}
