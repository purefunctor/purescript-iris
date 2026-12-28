import "../Safe.Coerce/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const Nothing = "Nothing";
export const coerceContainer = Unsafe_Coerce.unsafeCoerce;
export const coerceContainerReverse = Unsafe_Coerce.unsafeCoerce;
