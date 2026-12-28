export function constrainedIdentity(valueADict) {
  return (value) => value;
}
export function test(valueADict) {
  return /* @__PURE__ */ constrainedIdentity(valueADict);
}
export const $closed0 = /* @__PURE__ */ constrainedIdentity({});
