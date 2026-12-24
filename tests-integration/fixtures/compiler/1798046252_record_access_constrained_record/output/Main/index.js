export function config(dictionary) {
  return dictionary.config;
}
export function render(dictionary) {
  return dictionary.render;
}
export function renderer(renderADict) {
  return { run: /* @__PURE__ */ render(renderADict) };
}
export function given(renderADict) {
  return (value) => renderer.run(value);
}
export function inferred(renderADict) {
  return (value) => renderer.run(value);
}
export const config1 = { config: {
  size: 1 | 0,
  nested: { depth: 2 | 0 }
} };
export const renderInt = { render: ($int) => "int" };
export const renderBoolean = { render: ($boolean) => "boolean" };
export const size = config.size;
export const depth = config.nested.depth;
export const solved = renderer.run(1 | 0);
