import * as Data_Newtype from "../Data.Newtype/index.js";
import * as Safe_Coerce from "../Safe.Coerce/index.js";
export function useUnwrap(newtypeTHiddenIntDict) {
  return Data_Newtype.unwrap(newtypeTHiddenIntDict);
}
export function useCoerce(newtypeTHiddenIntDict) {
  return Safe_Coerce.coerce(newtypeTHiddenIntDict.Coercible0());
}
