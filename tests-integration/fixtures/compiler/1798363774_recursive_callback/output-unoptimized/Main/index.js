import * as Library from "../Library/index.js";
export function weighted(scale) {
  return (seed) => {
    return Library.fold((acc) => (n) => acc + /* @__PURE__ */ Math.imul(scale, n) | 0)(Library.observe(seed));
  };
}
