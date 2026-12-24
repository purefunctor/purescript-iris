export function offset(dictionary) {
  return dictionary.offset;
}
export function bind(value) {
  return (next) => {
    return (offsetDict) => (argument) => next(value)(argument);
  };
}
export function discard(value) {
  return (next) => {
    return (offsetDict) => (argument) => next(value)(argument);
  };
}
export function constant($a) {
  return 4 | 0;
}
export const offset1 = { offset: 10 | 0 };
export const bound = /* @__PURE__ */ bind(1 | 0)((first) => /* @__PURE__ */ bind(2 | 0)((second) => constant)(offset1))(offset1);
export const discarded = /* @__PURE__ */ discard(1 | 0)(($int) => /* @__PURE__ */ discard(2 | 0)(($int$1) => constant)(offset1))(offset1);
