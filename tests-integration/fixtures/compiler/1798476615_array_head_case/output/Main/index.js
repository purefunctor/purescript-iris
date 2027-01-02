import "../Data.Array/index.js";
export function firstOrEmpty(values) {
  if ((0 | 0) >= values.length) {
    return "";
  } else {
    const x = values[0 | 0];
    return x;
  }
}
