import * as Data_Bounded from "../Data.Bounded/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Show from "../Data.Show/index.js";
export function showBoth(showADict) {
  return (x) => (y) => Data_Show.show(showADict)(x) + Data_Show.show(showADict)(y);
}
export function same(eqADict) {
  return Data_Eq.eq(eqADict);
}
export function highest(boundedADict) {
  return Data_Bounded.top(boundedADict);
}
export function ordered(ordADict) {
  return (x) => (y) => Data_Ord.compare(ordADict)(x)(y);
}
export function smaller(ordADict) {
  return (x) => (y) => Data_Ord.lessThan(ordADict)(x)(y);
}
export function combine(monoidADict) {
  return (x) => Data_Semigroup.append(monoidADict.Semigroup0())(x)(Data_Monoid.mempty(monoidADict));
}
