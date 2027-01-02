import * as Record_Unsafe from "../Record.Unsafe/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
export function partial(g) {
  const x = g(3 | 0);
  return (y) => x - y | 0;
}
export function invoke(g) {
  return (r) => {
    return r.run(g(1 | 0))(g(2 | 0));
  };
}
export const alias = Unsafe_Coerce.unsafeCoerce;
export const total = 20 | 0;
export const get = Record_Unsafe.unsafeGet;
