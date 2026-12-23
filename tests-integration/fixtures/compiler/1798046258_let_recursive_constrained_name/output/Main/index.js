import * as $runtime from "../runtime.js";
export function render(dictionary) {
  return dictionary.render;
}
export const renderInt = { render: ($int) => "int" };
export const rendered = /* @__PURE__ */ (() => {
  let $lazy_renderer;
  let $lazy_choose;
  $lazy_renderer = $runtime.binding("renderer", () => {
    const unused = (value) => {
      return $lazy_choose()(value);
    };
    return /* @__PURE__ */ render(renderInt);
  });
  $lazy_choose = $runtime.binding("choose", () => {
    return ($continue) => $continue ? $lazy_renderer()(1 | 0) : "end";
  });
  const renderer = $lazy_renderer();
  const choose = $lazy_choose();
  return choose(true);
})();
