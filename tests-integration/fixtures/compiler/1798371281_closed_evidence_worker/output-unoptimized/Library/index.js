function worker(markADict) {
  return (x) => (y) => [x, y];
}
export function pair(markADict) {
  return worker(markADict);
}
export const markTypeInt = {};
