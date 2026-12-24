export function offset(dictionary) {
  return dictionary.offset;
}
export function render(dictionary) {
  return dictionary.render;
}
export function constrained(value) {
  return (other) => {
    return [/* @__PURE__ */ value(offset1), other];
  };
}
export function polymorphic($function) {
  return (value) => {
    return /* @__PURE__ */ $function(renderInt)(value);
  };
}
export const offset1 = { offset: 10 | 0 };
export const renderInt = { render: ($int) => "int" };
export const unconstrained = constrained((offsetDict) => 3 | 0)(1 | 0);
export const monomorphic = polymorphic((renderADict) => ($a) => "constant")(1 | 0);
