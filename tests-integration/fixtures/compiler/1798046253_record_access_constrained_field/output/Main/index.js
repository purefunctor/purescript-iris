export function render(dictionary) {
  return dictionary.render;
}
export const renderInt = { render: ($int) => "int" };
export const renderBoolean = { render: ($boolean) => "boolean" };
export const renderers = {
  solved: (renderIntDict) => ({ run: /* @__PURE__ */ render(renderIntDict) }),
  general: (renderADict) => ({ run: /* @__PURE__ */ render(renderADict) })
};
export const solved = (/* @__PURE__ */ renderers.solved(renderInt)).run(1 | 0);
export const general = [(/* @__PURE__ */ renderers.general(renderInt)).run(1 | 0), (/* @__PURE__ */ renderers.general(renderBoolean)).run(true)];
