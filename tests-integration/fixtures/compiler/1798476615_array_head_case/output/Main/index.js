import "../Data.Array/index.js";
export function firstOrEmpty(values) {
  if ((0 | 0) >= values.length) {
    return "";
  } else {
    return values[0 | 0];
  }
}
