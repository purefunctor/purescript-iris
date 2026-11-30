export function constrainedIdentity(valueADict) {
  return (value) => value;
}
export function test(valueADict) {
  return /* @__PURE__ */ constrainedIdentity(valueADict);
}
