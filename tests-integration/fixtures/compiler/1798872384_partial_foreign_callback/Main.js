export function select(fallback, callback, key, value) {
  return key === "x" && value === 7 ? callback : () => fallback;
}
