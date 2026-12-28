import "../Safe.Coerce/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
export const Proxy = "Proxy";
export const Nothing = "Nothing";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export const coerceProxy = Unsafe_Coerce.unsafeCoerce;
export const coerceMaybe = Unsafe_Coerce.unsafeCoerce;
export const coerceMaybeReverse = Unsafe_Coerce.unsafeCoerce;
export const coerceRecord = Unsafe_Coerce.unsafeCoerce;
export const coerceFunction = Unsafe_Coerce.unsafeCoerce;
