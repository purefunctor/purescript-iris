function worker(markADict) {
  return (x) => (y) => [x, y];
}
export function pair(markADict) {
  return worker(markADict);
}
export const $closed_Library_worker_0 = /* @__PURE__ */ worker({});
export const markTypeInt = {};
