import * as Record_Unsafe from "../Record.Unsafe/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
export function partial(g) {
  return alias((x) => (y) => x - y | 0)(g(3 | 0));
}
export function invoke(g) {
  return (r) => {
    return get("run")(r)(g(1 | 0))(g(2 | 0));
  };
}
export const alias = Unsafe_Coerce.unsafeCoerce;
export const total = alias((x) => x + (3 | 0) | 0)(17 | 0);
export const get = Record_Unsafe.unsafeGet;
