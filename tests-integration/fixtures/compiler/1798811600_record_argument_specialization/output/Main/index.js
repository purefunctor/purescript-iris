import "../Data.Semiring/index.js";
import * as Lib from "../Lib/index.js";
export function token($int) {
  return Lib.shared.token;
}
export function split(read) {
  const q = read(1 | 0) - read(2 | 0) | 0;
  return q + q | 0;
}
export const count = (23 | 0) - Lib.opaque.nested.count | 0;
export const strict = Lib.shared.nested.count;
export const run = Lib.iterate((x) => x + (1 | 0) | 0)({ seed: 3 | 0 });
