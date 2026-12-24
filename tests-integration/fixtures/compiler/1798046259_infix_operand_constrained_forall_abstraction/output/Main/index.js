export function render(dictionary) {
  return dictionary.render;
}
export function constrained($function) {
  return (value) => {
    return [/* @__PURE__ */ $function(renderInt)(value), /* @__PURE__ */ $function(renderBoolean)(true)];
  };
}
export const renderInt = { render: ($int) => "int" };
export const renderBoolean = { render: ($boolean) => "boolean" };
export const abstracted = constrained((renderADict) => /* @__PURE__ */ render(renderADict))(1 | 0);
