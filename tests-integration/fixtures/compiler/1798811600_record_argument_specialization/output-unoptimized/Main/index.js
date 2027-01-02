import * as Data_Semiring from "../Data.Semiring/index.js";
import * as Lib from "../Lib/index.js";
export function token($int) {
  return Lib.shared.token;
}
export function split(read) {
  const pair = {
    x: read(1 | 0),
    y: read(2 | 0)
  };
  const $result = pair.x - pair.y | 0;
  return Lib.twice({ q: $result });
}
export const count = Lib.config.nested.count - Lib.opaque.nested.count | 0;
export const strict = Lib.shared.nested.count;
export const run = Lib.iterate((x) => x + (1 | 0) | 0)({ seed: Lib.plus(Data_Semiring.semiringInt)(1 | 0)(2 | 0) });
