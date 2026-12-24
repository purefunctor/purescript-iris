export const Cell = "Cell";
export function exchange($cell) {
  return (value) => {
    return value;
  };
}
export function keep(value) {
  return ($b) => {
    return value;
  };
}
export function annotated(value) {
  return annotatedPeer(value);
}
export function annotatedPeer(value) {
  return keep(value)(($argument0) => annotated(value));
}
export function signed(value) {
  return signedPeer(value);
}
export function signedPeer(value) {
  return keep(value)(($argument0) => signed(value));
}
export function swap(value) {
  return exchange(cell)(value);
}
export function show(dictionary) {
  return dictionary.show;
}
export function contained(showADict) {
  return (value) => {
    return (count) => {
      const inner = /* @__PURE__ */ show(showADict);
      return keep(inner(value))(containedPeer(count));
    };
  };
}
export function containedPeer(count) {
  return keep(count)(/* @__PURE__ */ contained(showInt)(1 | 0)(count));
}
export const cell = keep("Cell")(($argument0) => swap);
export const showInt = { show: ($int) => "int" };
