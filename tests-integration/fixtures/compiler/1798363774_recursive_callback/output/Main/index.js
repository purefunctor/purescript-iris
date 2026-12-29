import * as Library from "../Library/index.js";
export function weighted(scale) {
  return (seed) => {
    return Library.fold((acc) => (n) => acc + (scale * n | 0) | 0)(Library.observe(seed));
  };
}
