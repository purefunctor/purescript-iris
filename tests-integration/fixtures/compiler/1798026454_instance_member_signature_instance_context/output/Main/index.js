export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function value(dictionary) {
  return dictionary.value;
}
export function extract(dictionary) {
  return dictionary.extract;
}
export function extractBox(valueADict) {
  return { extract: (valueADict$1) => ($box) => /* @__PURE__ */ value(valueADict$1) };
}
export const valueInt = { value: 42 | 0 };
export const extracted = /* @__PURE__ */ extract(/* @__PURE__ */ extractBox(valueInt))({
  tag: "Box",
  _1: 7 | 0
});
