import * as Data_Ord from "../Data.Ord/index.js";
export function showBoth(showADict) {
  return (x) => (y) => showADict.show(x) + showADict.show(y);
}
export function same(eqADict) {
  return eqADict.eq;
}
export function highest(boundedADict) {
  return boundedADict.top;
}
export function ordered(ordADict) {
  return (x) => (y) => ordADict.compare(x)(y);
}
export function smaller(ordADict) {
  return (x) => (y) => Data_Ord.lessThan(ordADict)(x)(y);
}
export function combine(monoidADict) {
  return (x) => monoidADict.Semigroup0().append(x)(monoidADict.mempty);
}
