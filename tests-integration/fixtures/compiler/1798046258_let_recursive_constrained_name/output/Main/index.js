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
    return render;
  });
  $lazy_choose = $runtime.binding("choose", () => {
    return ($continue) => $continue ? /* @__PURE__ */ $lazy_renderer()(renderInt)(1 | 0) : "end";
  });
  const renderer = $lazy_renderer();
  const choose = $lazy_choose();
  return choose(true);
})();
export const renderedByFirstUse = /* @__PURE__ */ (() => {
  let $lazy_later;
  let $lazy_earlier;
  $lazy_later = $runtime.binding("later", () => {
    return ($continue) => $continue ? $lazy_earlier()(1 | 0) : "end";
  });
  $lazy_earlier = $runtime.binding("earlier", () => {
    const unused = (value) => {
      return $lazy_later()(value);
    };
    return /* @__PURE__ */ render(renderInt);
  });
  const later = $lazy_later();
  const earlier = $lazy_earlier();
  return later(true);
})();
