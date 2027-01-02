import "../Data.Array/index.js";
export function firstOrEmpty(values) {
  const array = values;
  if ((0 | 0) >= array.length) {
    return "";
  } else {
    const x = array[0 | 0];
    return x;
  }
}
