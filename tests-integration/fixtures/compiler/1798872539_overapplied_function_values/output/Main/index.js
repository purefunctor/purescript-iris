import * as Record_Unsafe from "../Record.Unsafe/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
export function partial(g) {
  return Unsafe_Coerce.unsafeCoerce((x) => (y) => x - y | 0)(g(3 | 0));
}
export function invoke(g) {
  return (r) => {
    return Record_Unsafe.unsafeGet("run")(r)(g(1 | 0))(g(2 | 0));
  };
}
export const alias = Unsafe_Coerce.unsafeCoerce;
export const total = Unsafe_Coerce.unsafeCoerce((x) => x + (3 | 0) | 0)(17 | 0);
export const get = Record_Unsafe.unsafeGet;
