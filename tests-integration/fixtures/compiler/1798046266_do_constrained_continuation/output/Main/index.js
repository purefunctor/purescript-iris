export function offset(dictionary) {
  return dictionary.offset;
}
export function bind(value) {
  return (next) => {
    return /* @__PURE__ */ next(value)(offset1);
  };
}
export const offset1 = { offset: 10 | 0 };
export const result = bind(1 | 0)((first) => (offsetDict) => bind(2 | 0)((second) => (offsetDict$1) => first));
