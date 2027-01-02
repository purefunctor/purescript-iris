import * as Data_Newtype from "../Data.Newtype/index.js";
import "../Safe.Coerce/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
export function useUnwrap(newtypeTHiddenIntDict) {
  return Data_Newtype.unwrap(newtypeTHiddenIntDict);
}
export function useCoerce(newtypeTHiddenIntDict) {
  const coercibleABDict = newtypeTHiddenIntDict.Coercible0();
  return Unsafe_Coerce.unsafeCoerce;
}
