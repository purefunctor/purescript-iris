export function offset(dictionary) {
  return dictionary.offset;
}
export function constant(offsetDict) {
  return ($a) => /* @__PURE__ */ offset(offsetDict);
}
export function bind($function) {
  return (next) => {
    return next($function("bind"));
  };
}
export function map(next) {
  return ($function) => {
    return next($function("map"));
  };
}
export const offset1 = { offset: 10 | 0 };
export const bound = bind(/* @__PURE__ */ constant(offset1))((value) => value);
export const mapped = map((value) => value)(/* @__PURE__ */ constant(offset1));
