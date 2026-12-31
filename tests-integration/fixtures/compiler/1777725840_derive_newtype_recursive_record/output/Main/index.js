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
  return Data_Eq.eqRec({})(Data_Eq.eqRowCons(Data_Eq.eqRowCons(Data_Eq.eqRowNil)({})({ reflectSymbol: ($proxy) => "tail" })(eqMaybe(eqListType(eqADict))))({})({ reflectSymbol: ($proxy) => "head" })(Data_Eq.eqInt));
}
