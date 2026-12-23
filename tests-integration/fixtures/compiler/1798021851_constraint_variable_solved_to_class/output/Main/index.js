export const Box = "Box";
export function value(dictionary) {
  return dictionary.value;
}
export function need(dictionary) {
  return ($box) => 0 | 0;
}
export function apply(f) {
  return (a) => {
    return f(a);
  };
}
export function fromGiven(valueIntDict) {
  return /* @__PURE__ */ need(valueIntDict)(box);
}
export const valueInt = { value: 42 | 0 };
export const box = "Box";
export const fromArgument = /* @__PURE__ */ need(valueInt)(box);
export const fromLaterArgument = apply(/* @__PURE__ */ need(valueInt))(box);
