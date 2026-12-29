import * as Partial_Unsafe from "../Partial.Unsafe/index.js";
export function updated(x) {
  return {
    ...{
      label: 1 | 0,
      label: 2 | 0
    },
    label: x
  }.label;
}
export function earlierCrash($unit) {
  return {
    label: Partial_Unsafe.unsafeCrashWith("earlier duplicate"),
    label: 2 | 0
  }.label;
}
export function updatedCrash($unit) {
  return {
    ...{
      label: 1 | 0,
      label: Partial_Unsafe.unsafeCrashWith("overwritten")
    },
    label: 3 | 0
  }.label;
}
export const lastWins = 2 | 0;
export const updatedLiteral = /* @__PURE__ */ (() => {
  return {
    ...{
      label: 1 | 0,
      label: 2 | 0
    },
    label: 3 | 0
  }.label;
})();
