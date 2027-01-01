import "../Data.Array/index.js";
export function sample(read) {
  return {
    values: [
      read(7 | 0),
      12 | 0,
      read(3 | 0)
    ],
    score: 15 | 0
  };
}
export function choose(read) {
  return [read(2 | 0), read(4 | 0)];
}
