import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Monoid from "../Data.Monoid/index.js";
import * as Data_Newtype from "../Data.Newtype/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Data_Semigroup from "../Data.Semigroup/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function step(bindMDict) {
  return (action) => (next) => Control_Bind.bind(bindMDict)(action)(next);
}
export function ignore(functorFDict) {
  return (action) => Data_Functor.map(functorFDict)(($b) => Data_Unit.unit)(action);
}
export function same(eqADict) {
  return Data_Eq.eq(eqADict);
}
export function describe(showADict) {
  return (value) => Data_Show.show(showADict)(value);
}
export function order(ordADict) {
  return (left) => (right) => Data_Ord.compare(ordADict)(left)(right);
}
export function compared(ordADict) {
  return Data_Ord.compare(ordADict);
}
export function shown(showADict) {
  return Data_Show.show(showADict);
}
export function joined(semigroupADict) {
  return Data_Semigroup.append(semigroupADict);
}
export function shownEta(showADict) {
  return (value) => Data_Show.show(showADict)(value);
}
export function unEta(newtypeTADict) {
  return (t) => Data_Newtype.unwrap(newtypeTADict)(t);
}
export function round(newtypeTADict) {
  return (t) => Data_Newtype.unwrap(newtypeTADict)(t);
}
export function tag(dictionary) {
  return dictionary.tag;
}
export function marked(markerADict) {
  return (x) => x;
}
export function useless(taggedADict) {
  return (x) => {
    const markerADict = taggedADict.Marker0();
    return x;
  };
}
export function shownAlways(showADict) {
  return Data_Show.show(showADict);
}
export function joinedAlways(semigroupADict) {
  return Data_Semigroup.append(semigroupADict);
}
export function emptyAlways(monoidADict) {
  return Data_Monoid.mempty(monoidADict);
}
