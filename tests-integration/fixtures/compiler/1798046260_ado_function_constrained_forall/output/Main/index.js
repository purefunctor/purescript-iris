export function offset(dictionary) {
  return dictionary.offset;
}
export function map($function) {
  return ($int) => {
    return (offsetDict) => ($a) => /* @__PURE__ */ offset(offsetDict);
  };
}
export function apply($function) {
  return ($int) => {
    return $function("apply");
  };
}
export const offset1 = { offset: 10 | 0 };
export const applied = apply(/* @__PURE__ */ map((first) => (second) => first)(1 | 0)(offset1))(2 | 0);
