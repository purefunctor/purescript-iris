import * as Data_Eq from "../Data.Eq/index.js";
export const Nothing = "Nothing";
export const Just = ($value0) => ({
  tag: "Just",
  _1: $value0
});
export function eqMaybe(eqADict) {
  return { eq: ($maybe) => ($maybe$1) => true };
}
export function eqListType(eqADict) {
  const $function = Data_Eq.eqRec({});
  const eqADict$1 = eqListType(eqADict);
  const $result = { eqRecord: ($proxy) => {
    return (ra) => {
      return (rb) => {
        const arg = ra.tail;
        const arg$1 = rb.tail;
        return ra.head === rb.head;
      };
    };
  } };
  return $function($result);
}
