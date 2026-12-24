export function render(dictionary) {
  return dictionary.render;
}
export const renderInt = { render: ($int) => "int" };
export const renderBoolean = { render: ($boolean) => "boolean" };
export const renderers = {
  solved: (renderIntDict) => ({ run: /* @__PURE__ */ render(renderIntDict) }),
  general: (renderADict) => ({ run: /* @__PURE__ */ render(renderADict) })
};
export const solved = renderers.solved.run(1 | 0);
export const general = [renderers.general.run(1 | 0), renderers.general.run(true)];
