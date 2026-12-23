export const Proxy = "Proxy";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const Wrap = ($value0) => ({
  tag: "Wrap",
  _1: $value0
});
export function makeBox(t) {
  return {
    tag: "Box",
    _1: ($a) => t
  };
}
export function makeWrap(t) {
  return {
    tag: "Wrap",
    _1: ($a) => t
  };
}
export function makeRow($t) {
  return "Proxy";
}
export function rowToList(rowToListRowListDict) {
  return ($proxy) => "Proxy";
}
export function escapingNominal(coercibleBoxFunctionBoxFunctionDict) {
  return (t) => makeBox(t);
}
export function escapingRepresentational(coercibleFunctionFunctionDict) {
  return (t) => makeWrap(t);
}
export function escapingRowToList(rowToListRowConsFunctionNilDict) {
  return (t) => /* @__PURE__ */ rowToList(rowToListRowConsFunctionNilDict)(makeRow(t));
}
export function solvable(coercibleBoxFunctionBoxFunctionDict) {
  return (t) => makeBox(t);
}
