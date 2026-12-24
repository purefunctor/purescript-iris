export function offset(dictionary) {
  return dictionary.offset;
}
export function constant(offsetDict) {
  return ($a) => /* @__PURE__ */ offset(offsetDict);
}
export function select($int) {
  return ($int$1) => {
    return (offsetDict) => /* @__PURE__ */ constant(offsetDict);
  };
}
export function polymorphic($function) {
  return (value) => {
    return $function(value);
  };
}
export const offset1 = { offset: 10 | 0 };
export const backticks = polymorphic(/* @__PURE__ */ constant(offset1))(1 | 0);
export const operators = polymorphic(/* @__PURE__ */ select(1 | 0)(2 | 0)(offset1))(3 | 0);
