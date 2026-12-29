import "../Safe.Coerce/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
export function test(coercibleBADict) {
  return Unsafe_Coerce.unsafeCoerce;
}
function test_(coercibleBADict) {
  return (value) => value;
}
export { test_ as "test'" };
