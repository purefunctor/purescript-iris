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
  return (value) => (/* @__PURE__ */ renderer(renderADict)).run(value);
}
export function inferred(renderADict) {
  return (value) => (/* @__PURE__ */ renderer(renderADict)).run(value);
}
export const config1 = { config: {
  size: 1 | 0,
  nested: { depth: 2 | 0 }
} };
const configDictConfig = /* @__PURE__ */ config(config1);
export const renderInt = { render: ($int) => "int" };
export const renderBoolean = { render: ($boolean) => "boolean" };
export const size = configDictConfig.size;
export const depth = configDictConfig.nested.depth;
export const solved = (/* @__PURE__ */ renderer(renderInt)).run(1 | 0);
