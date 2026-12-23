export const First = "First";
export const Second = "Second";
export function walk(dictionary) {
  return dictionary.walk;
}
export const stepFirst = (() => {
  throw new Error("Top-level value initializer cycle");
})();
export const walkFirst = (() => {
  throw new Error("Top-level value initializer cycle");
})();
export const stepSecond = (() => {
  throw new Error("Top-level value initializer cycle");
})();
export const walkSecond = (() => {
  throw new Error("Top-level value initializer cycle");
})();
