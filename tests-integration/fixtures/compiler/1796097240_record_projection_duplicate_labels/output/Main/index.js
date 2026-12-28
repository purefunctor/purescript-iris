import "../Partial.Unsafe/index.js";
import { _crashWith as Partial__crashWith } from "../Partial/foreign.js";
export function updated(x) {
  return x;
}
export function earlierCrash($unit) {
  return {
    label: /* @__PURE__ */ Partial__crashWith("earlier duplicate"),
    label: 2 | 0
  }.label;
}
export function updatedCrash($unit) {
  return {
    ...{
      label: 1 | 0,
      label: /* @__PURE__ */ Partial__crashWith("overwritten")
    },
    label: 3 | 0
  }.label;
}
export const lastWins = 2 | 0;
export const updatedLiteral = 3 | 0;
