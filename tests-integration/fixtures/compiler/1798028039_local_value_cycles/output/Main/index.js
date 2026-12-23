import * as $runtime from "../runtime.js";
export function keep(a) {
  return ($b) => {
    return a;
  };
}
export function whereSelf($int) {
  let $lazy_inner;
  $lazy_inner = $runtime.binding("inner", () => {
    return $lazy_inner();
  });
  const inner = $lazy_inner();
  return inner;
}
export function letGroup(x) {
  let $lazy_alpha;
  let $lazy_beta;
  $lazy_alpha = $runtime.binding("alpha", () => {
    return keep((y) => y)($lazy_beta());
  });
  $lazy_beta = $runtime.binding("beta", () => {
    return (y$1) => $lazy_alpha()(y$1);
  });
  const alpha = $lazy_alpha();
  const beta = $lazy_beta();
  return alpha(x);
}
export const letSelf = /* @__PURE__ */ (() => {
  let $lazy_inner;
  $lazy_inner = $runtime.binding("inner", () => {
    return $lazy_inner();
  });
  const inner = $lazy_inner();
  return inner;
})();
