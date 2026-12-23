export const loopA = (() => {
  throw new Error("Top-level value initializer cycle");
})();
export const loopB = (() => {
  throw new Error("Top-level value initializer cycle");
})();
