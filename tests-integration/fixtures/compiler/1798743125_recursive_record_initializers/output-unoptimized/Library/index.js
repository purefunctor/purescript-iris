import * as $runtime from "../runtime.js";
export function counter(limit) {
  let $lazy_loop;
  $lazy_loop = $runtime.binding("loop", () => {
    return {
      start: 1 | 0,
      step: (n) => n >= limit ? n : $lazy_loop().step(n + (1 | 0) | 0)
    };
  });
  const loop = $lazy_loop();
  return loop;
}
export function knot(value) {
  let $lazy_loop;
  $lazy_loop = $runtime.binding("loop", () => {
    return {
      self: $lazy_loop(),
      value
    };
  });
  const loop = $lazy_loop();
  return loop;
}
