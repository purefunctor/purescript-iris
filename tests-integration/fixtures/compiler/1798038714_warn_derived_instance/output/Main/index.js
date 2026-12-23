export const Box = "Box";
export function free(dictionary) {
  return dictionary.free;
}
export function freeBox(warnBesideTextQuoteBDict) {
  return { free: ($box) => 1 | 0 };
}
export const freeWrapped = /* @__PURE__ */ freeBox({});
export const used = /* @__PURE__ */ free(freeWrapped)("Box");
