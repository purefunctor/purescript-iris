export const bound = (() => {
  throw new Error("Top-level value initializer cycle");
})();
export const discarded = (() => {
  throw new Error("Top-level value initializer cycle");
})();
