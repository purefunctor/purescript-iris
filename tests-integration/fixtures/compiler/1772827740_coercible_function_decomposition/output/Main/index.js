import "../Safe.Coerce/index.js";
import * as Unsafe_Coerce from "../Unsafe.Coerce/index.js";
export function over(newtypeTADict) {
  return (newtypeSBDict) => {
    return ($function) => Unsafe_Coerce.unsafeCoerce;
  };
}
export function under(newtypeTADict) {
  return (newtypeSBDict) => {
    return ($function) => Unsafe_Coerce.unsafeCoerce;
  };
}
export function alaF(coercibleFTFADict) {
  return (coercibleGSGBDict) => {
    return (newtypeTADict) => {
      return (newtypeSBDict) => {
        return ($function) => Unsafe_Coerce.unsafeCoerce;
      };
    };
  };
}
export const newtypeAgeInt = { Coercible0: () => ({}) };
export const coerceFn = Unsafe_Coerce.unsafeCoerce;
