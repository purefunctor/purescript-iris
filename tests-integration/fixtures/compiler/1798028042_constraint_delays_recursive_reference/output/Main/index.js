export function render(dictionary) {
  return dictionary.render;
}
export function keep(a) {
  return ($b) => {
    return a;
  };
}
export function alpha(renderADict) {
  return keep(/* @__PURE__ */ render(renderADict))(beta);
}
export function beta(x) {
  return /* @__PURE__ */ alpha(renderInt)(x);
}
export function withRender(f) {
  return /* @__PURE__ */ f(renderInt)(1 | 0);
}
export function delta($int) {
  return gamma;
}
export const renderInt = { render: (x) => x };
export const gamma = withRender((renderADict) => keep(/* @__PURE__ */ render(renderADict))(delta));
