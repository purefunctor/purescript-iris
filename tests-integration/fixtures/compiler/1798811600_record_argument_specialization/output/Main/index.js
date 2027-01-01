import "../Data.Semiring/index.js";
import * as Lib from "../Lib/index.js";
export function split(read) {
  return Lib.twice({ q: read(1 | 0) - read(2 | 0) | 0 });
}
export const run = Lib.iterate((x) => x + (1 | 0) | 0)({ seed: 3 | 0 });
